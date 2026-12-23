//! Übertragungswege zur Steuerung: serielle Schnittstelle (USB), Netzwerk (TCP/Telnet) und Simulator.

use std::io;
use std::net::{TcpStream, ToSocketAddrs};
use std::time::{Duration, Instant};

/// So lange wartet das Lesen höchstens auf das erste Zeichen (bestimmt den Takt des Treibers).
const READ_WAIT: Duration = Duration::from_millis(5);
/// So lange darf das Schreiben stocken, bevor die Verbindung als verloren gilt. USB hängt gelegentlich kurz (Energiesparen,
/// Last, Störungen vom Laser); die Steuerung arbeitet so lange ihren Puffer ab und wartet danach mit Laser aus (M4).
pub const WRITE_LIMIT: Duration = Duration::from_secs(10);

pub trait Transport: Send {
    fn write_all(&mut self, data: &[u8]) -> io::Result<()>;
    /// Liest verfügbare Bytes; `Ok(0)`, wenn gerade nichts anliegt.
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize>;
    /// Zeitgrenze für stockendes Schreiben ändern (kurz beim letzten Stoppversuch vor dem Trennen).
    fn set_write_limit(&mut self, _limit: Duration) {}
}

/// Schreibt alles und wartet dabei geduldig: „gerade nichts übernommen“ ist kein Fehler, solange `limit` nicht
/// abgelaufen ist. (`write_all` der Standardbibliothek bricht dagegen sofort ab.)
fn write_patiently(out: &mut dyn io::Write, mut data: &[u8], limit: Duration) -> io::Result<()> {
    let start = Instant::now();
    while !data.is_empty() {
        match out.write(data) {
            Ok(n) => data = &data[n..],
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                ) => {}
            Err(e) => return Err(e),
        }
        if !data.is_empty() {
            if start.elapsed() >= limit {
                let text = format!("die Verbindung nimmt seit {:.0} s keine Daten mehr an", limit.as_secs_f64());
                return Err(io::Error::new(io::ErrorKind::TimedOut, text));
            }
            std::thread::sleep(Duration::from_millis(1));
        }
    }
    Ok(())
}

#[cfg(windows)]
type Port = serialport::COMPort;
#[cfg(not(windows))]
type Port = serialport::TTYPort;

pub struct SerialTransport {
    port: Port,
    write_limit: Duration,
}

/// serialport kennt nur **eine** Zeitgrenze für beide Richtungen. Unter Windows meldet `WriteFile` nach deren Ablauf
/// „0 Bytes geschrieben“; mit den 5 ms fürs Lesen brach dadurch jeder kurze USB-Hänger den Job ab. Außerdem darf hier
/// nichts wiederholt werden, was der USB-Treiber vielleicht schon übertragen hat – deshalb eine lange eigene Grenze.
#[cfg(windows)]
fn set_timeouts(port: &Port, write: Duration) -> io::Result<()> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Devices::Communication::{COMMTIMEOUTS, SetCommTimeouts};
    let t = COMMTIMEOUTS {
        ReadIntervalTimeout: u32::MAX,
        ReadTotalTimeoutMultiplier: u32::MAX,
        ReadTotalTimeoutConstant: READ_WAIT.as_millis() as u32,
        WriteTotalTimeoutMultiplier: 0,
        WriteTotalTimeoutConstant: write.as_millis() as u32,
    };
    // SAFETY: gültiges Handle des offenen Anschlusses, `t` lebt über den Aufruf hinaus.
    if unsafe { SetCommTimeouts(port.as_raw_handle(), &t) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

impl SerialTransport {
    pub fn open(name: &str, baud: u32) -> io::Result<Self> {
        let port = serialport::new(name, baud)
            .timeout(READ_WAIT)
            .open_native()
            .map_err(|e| io::Error::other(format!("{name}: {e}")))?;
        #[cfg(windows)]
        set_timeouts(&port, WRITE_LIMIT)?;
        Ok(Self { port, write_limit: WRITE_LIMIT })
    }
}

impl Transport for SerialTransport {
    fn write_all(&mut self, data: &[u8]) -> io::Result<()> {
        // Kein `flush`: es hätte keine Zeitgrenze und brächte nichts, der Treiber hat die Daten bereits.
        write_patiently(&mut self.port, data, self.write_limit)
    }

    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        match io::Read::read(&mut self.port, buf) {
            Ok(n) => Ok(n),
            Err(e) if e.kind() == io::ErrorKind::TimedOut || e.kind() == io::ErrorKind::WouldBlock => Ok(0),
            Err(e) => Err(e),
        }
    }

    fn set_write_limit(&mut self, limit: Duration) {
        self.write_limit = limit;
        #[cfg(windows)]
        let _ = set_timeouts(&self.port, limit);
    }
}

/// Rohe TCP-Verbindung, wie sie FluidNC, grblHAL oder ESP3D als „Telnet“ anbieten (Standard-Port 23).
pub struct TcpTransport {
    stream: TcpStream,
    write_limit: Duration,
}

impl TcpTransport {
    pub fn connect(address: &str) -> io::Result<Self> {
        let addr = with_default_port(address);
        let mut last = io::Error::other(format!("{addr}: Adresse nicht gefunden"));
        for sa in addr.to_socket_addrs()? {
            match TcpStream::connect_timeout(&sa, Duration::from_secs(3)) {
                Ok(stream) => {
                    stream.set_nodelay(true)?;
                    stream.set_read_timeout(Some(READ_WAIT))?;
                    // Ohne Grenze hinge der Treiber bei abgerissenem WLAN minutenlang im Schreiben fest.
                    stream.set_write_timeout(Some(WRITE_LIMIT))?;
                    return Ok(Self { stream, write_limit: WRITE_LIMIT });
                }
                Err(e) => last = io::Error::other(format!("{addr}: {e}")),
            }
        }
        Err(last)
    }
}

/// Ergänzt Port 23, falls die Adresse keinen enthält.
pub fn with_default_port(address: &str) -> String {
    let a = address.trim();
    let has_port = match a.rsplit_once(':') {
        // IPv6 ohne Klammern enthält mehrere Doppelpunkte und keinen Port
        Some((host, port)) => {
            !port.is_empty() && port.chars().all(|c| c.is_ascii_digit()) && !host.contains(':')
                || a.starts_with('[') && a.contains("]:")
        }
        None => false,
    };
    if has_port { a.to_string() } else { format!("{a}:23") }
}

impl Transport for TcpTransport {
    fn write_all(&mut self, data: &[u8]) -> io::Result<()> {
        write_patiently(&mut self.stream, data, self.write_limit)
    }

    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        match io::Read::read(&mut self.stream, buf) {
            Ok(0) => Err(io::Error::new(io::ErrorKind::ConnectionAborted, "Gegenstelle hat die Verbindung beendet")),
            Ok(n) => Ok(n),
            Err(e) if e.kind() == io::ErrorKind::TimedOut || e.kind() == io::ErrorKind::WouldBlock => Ok(0),
            Err(e) => Err(e),
        }
    }

    fn set_write_limit(&mut self, limit: Duration) {
        self.write_limit = limit;
        let _ = self.stream.set_write_timeout(Some(limit));
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PortInfo {
    pub name: String,
    pub description: String,
}

pub const SIMULATOR_PORT: &str = "Simulator";
/// Eintrag in der Anschlussliste für eine Netzwerkverbindung; die Adresse folgt als `tcp:host:port`.
pub const NETWORK_PORT: &str = "Netzwerk";
pub const TCP_PREFIX: &str = "tcp:";

/// Verfügbare serielle Anschlüsse plus der eingebaute Simulator.
pub fn available_ports() -> Vec<PortInfo> {
    let mut ports: Vec<PortInfo> = serialport::available_ports()
        .unwrap_or_default()
        .into_iter()
        .map(|p| {
            let description = match &p.port_type {
                serialport::SerialPortType::UsbPort(u) => {
                    let product = u.product.clone().unwrap_or_else(|| "USB".into());
                    format!("{product} ({:04X}:{:04X})", u.vid, u.pid)
                }
                serialport::SerialPortType::BluetoothPort => "Bluetooth".into(),
                serialport::SerialPortType::PciPort => "PCI".into(),
                serialport::SerialPortType::Unknown => String::new(),
            };
            PortInfo { name: p.port_name, description }
        })
        .collect();
    ports.sort_by(|a, b| a.name.cmp(&b.name));
    ports.push(PortInfo { name: NETWORK_PORT.into(), description: "WLAN/LAN, z. B. FluidNC".into() });
    ports.push(PortInfo { name: SIMULATOR_PORT.into(), description: "Ohne Laser testen".into() });
    ports
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Anschluss, der erst eine Weile nichts annimmt (wie Windows nach Ablauf der Zeitgrenze: 0 Bytes) und dann nur
    /// stückweise.
    struct Stalling {
        until: Instant,
        got: Vec<u8>,
    }

    impl io::Write for Stalling {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            if Instant::now() < self.until {
                return Ok(0);
            }
            let n = buf.len().min(3);
            self.got.extend_from_slice(&buf[..n]);
            Ok(n)
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    fn stalling(ms: u64) -> Stalling {
        Stalling { until: Instant::now() + Duration::from_millis(ms), got: Vec::new() }
    }

    /// Ursache der Jobabbrüche vom 23.12.2026: ein USB-Hänger über 5 ms galt als Schreibfehler.
    #[test]
    fn short_stall_loses_nothing() {
        let data = b"G1 X12.345 Y67.89 F6000 S350\n";
        // So verhielt es sich vorher: „failed to write whole buffer“
        let old = io::Write::write_all(&mut stalling(80), data).unwrap_err();
        assert_eq!(old.kind(), io::ErrorKind::WriteZero);
        let mut port = stalling(80);
        write_patiently(&mut port, data, Duration::from_secs(5)).unwrap();
        assert_eq!(port.got, data);
    }

    #[test]
    fn dead_connection_is_given_up() {
        let start = Instant::now();
        let e = write_patiently(&mut stalling(60_000), b"?", Duration::from_millis(100)).unwrap_err();
        assert_eq!(e.kind(), io::ErrorKind::TimedOut);
        assert!(start.elapsed() < Duration::from_secs(5));
    }

    #[test]
    fn default_port() {
        assert_eq!(with_default_port(" 192.168.4.1 "), "192.168.4.1:23");
        assert_eq!(with_default_port("laser.local:8080"), "laser.local:8080");
        assert_eq!(with_default_port("[fe80::1]:23"), "[fe80::1]:23");
    }
}
