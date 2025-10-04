# escpos-cli

A simple **command-line tool** written in Rust to print text receipts and control ESC/POS-compatible USB printers.  
This project is useful for thermal receipt printers (Epson, Star, Bixolon, etc.) that support the ESC/POS command set.

---

## Features

Print text with formatting options

#### CLI Options

| Option        | Description |
|---------------|-------------|
| `--text`      | Text to print (**required**) |
| `--align`     | Text alignment: `left`, `center`, `right` (default: `left`) |
| `--font`      | Font: `a`, `b`, `c` (default: `a`) |
| `--width`     | Text width multiplier `1–8` (default: `1`) |
| `--height`    | Text height multiplier `1–8` (default: `1`) |
| `--bold`      | Enable bold text |
| `--underline` | Underline: `0=off`, `1=single`, `2=double` (default: `0`) |
| `--feed`      | Feed lines after text (default: `0`) |
| `--cut`       | Cut paper after printing |
| `--vid`       | USB Vendor ID in hex (default: `0456`) |
| `--pid`       | USB Product ID in hex (default: `0808`) |
| `--interface` | USB interface number (default: `0`) |
| `--out-ep`    | USB OUT endpoint address (default: `3`) |


You can find the right bEndpointAddress:

Check VIDPID using lsusb:
```bash
lsusb
```
```bash
Bus 001 Device 010: ID 0456:0808 Analog Devices, Inc. USB Portable Printer
```

Grabbing endpoint:
```bash
lsusb -vvv -d 0456:0808 | grep bEndpointAddress
```
```bash
        bEndpointAddress     0x03  EP 3 OUT
```

---

## Installation

Clone the repository and build:

```bash
git clone https://github.com/imnotniki/escpos-cli.git
cd escpos-cli
cargo build --release
```

---

## Permissions

On Linux, you may need permission to access the USB device.

Create a udev rule (replace 0456/0808 with your VID/PID):
```bash
sudo nano /etc/udev/rules.d/99-printer.rules
```

```bash
SUBSYSTEM=="usb", ATTRS{idVendor}=="0456", ATTRS{idProduct}=="0808", MODE="0666"
```

Reload rules:
```bash
sudo udevadm control --reload-rules
sudo udevadm trigger
```