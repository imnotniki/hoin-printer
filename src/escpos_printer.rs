use rusb::{DeviceHandle, GlobalContext};
use std::time::Duration;

pub struct UsbPrinter {
    handle: DeviceHandle<GlobalContext>,
    out_ep: u8,
    timeout: Duration,
}

impl UsbPrinter {
    pub fn new(vid: u16, pid: u16, interface: u8, out_ep: u8) -> rusb::Result<Self> {
        let handle = rusb::open_device_with_vid_pid(vid, pid)
            .ok_or(rusb::Error::NoDevice)?;

        let _ = handle.detach_kernel_driver(interface);
        handle.claim_interface(interface)?;

        Ok(Self {
            handle,
            out_ep,
            timeout: Duration::from_secs(1),
        })
    }

    pub fn write(&mut self, data: &[u8]) -> rusb::Result<usize> {
        self.handle.write_bulk(self.out_ep, data, self.timeout)
    }

    pub fn init(&mut self) -> rusb::Result<usize> { self.write(b"\x1b@") }
    pub fn text(&mut self, txt: &str) -> rusb::Result<usize> { self.write(txt.as_bytes()) }
    pub fn textln(&mut self, txt: &str) -> rusb::Result<usize> {
        let mut buf = txt.as_bytes().to_vec();
        buf.push(b'\n');
        self.write(&buf)
    }
    pub fn feed(&mut self, n: u8) -> rusb::Result<usize> { self.write(&[0x1b, b'd', n]) }
    pub fn set_align(&mut self, align: u8) -> rusb::Result<usize> { self.write(&[0x1b, b'a', align]) }
    pub fn set_bold(&mut self, on: bool) -> rusb::Result<usize> { self.write(&[0x1b, b'E', if on { 1 } else { 0 }]) }
    pub fn set_underline(&mut self, mode: u8) -> rusb::Result<usize> { self.write(&[0x1b, b'-', mode]) }
    pub fn set_size(&mut self, width: u8, height: u8) -> rusb::Result<usize> {
        let size = ((width - 1) << 4) | (height - 1);
        self.write(&[0x1d, b'!', size])
    }
    pub fn set_font(&mut self, font: u8) -> rusb::Result<usize> {
        self.write(&[0x1b, b'M', font])
    }
    pub fn cut(&mut self) -> rusb::Result<usize> { self.write(&[0x1d, b'V', 0x00]) }
}
