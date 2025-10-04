mod escpos_printer;
mod server;

use escpos_printer::UsbPrinter;
use clap::{Parser, ValueEnum};
use std::net::SocketAddr;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[arg(long)]
    text: Option<String>,

    #[arg(long)]
    serve: Option<String>,

    #[arg(long, default_value="left")]
    align: Align,

    #[arg(long, default_value="a")]
    font: Font,

    #[arg(long, default_value="1")]
    width: u8,

    #[arg(long, default_value="1")]
    height: u8,

    #[arg(long, default_value_t = false)]
    bold: bool,

    #[arg(long, default_value="0")]
    underline: u8,

    #[arg(long, default_value="3")]
    feed: u8,

    #[arg(long, default_value_t = false)]
    cut: bool,

    #[arg(long, default_value="0456")]
    vid: String,

    #[arg(long, default_value="0808")]
    pid: String,

    #[arg(long, default_value="0")]
    interface: u8,

    #[arg(long, default_value="3")]
    out_ep: u8,
}

#[derive(ValueEnum, Clone, Debug)]
enum Align { Left, Center, Right }

#[derive(ValueEnum, Clone, Debug)]
enum Font { A, B, C }

fn print_text(
    vid: u16,
    pid: u16,
    interface: u8,
    out_ep: u8,
    text: &str,
    align: &Align,
    font: &Font,
    width: u8,
    height: u8,
    bold: bool,
    underline: u8,
    feed: u8,
    cut: bool,
) -> rusb::Result<()> {
    let mut printer = UsbPrinter::new(vid, pid, interface, out_ep)?;
    printer.init()?;

    match align {
        Align::Left => { printer.set_align(0)?; }
        Align::Center => { printer.set_align(1)?; }
        Align::Right => { printer.set_align(2)?; }
    }

    match font {
        Font::A => { printer.set_font(0)?; }
        Font::B => { printer.set_font(1)?; }
        Font::C => { printer.set_font(2)?; }
    }

    printer.set_size(width, height)?;
    printer.set_bold(bold)?;
    printer.set_underline(underline)?;
    printer.textln(text)?;

    if feed > 0 {
        printer.feed(feed)?;
    }

    if cut {
        printer.cut()?;
    }

    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let vid = u16::from_str_radix(&args.vid, 16)?;
    let pid = u16::from_str_radix(&args.pid, 16)?;

    if let Some(address) = args.serve {
        let addr: SocketAddr = address.parse()?;
        let config = server::PrinterConfig {
            vid,
            pid,
            interface: args.interface,
            out_ep: args.out_ep,
        };
        
        println!("Starting server on {}", addr);
        server::run_server(addr, config).await?;
    } else {
        let text = args.text.expect("--text is required when not using --serve");
        
        print_text(
            vid,
            pid,
            args.interface,
            args.out_ep,
            &text,
            &args.align,
            &args.font,
            args.width,
            args.height,
            args.bold,
            args.underline,
            args.feed,
            args.cut,
        )?;

        println!("Print job sent successfully.");
    }

    Ok(())
}