mod idotmatrix;
mod clock;
mod render;

use std::path::PathBuf;
use std::time::Duration;

use anyhow::{Context, Result};
use jiff::Timestamp;
use clap::Parser;

use tokio::time::sleep;

use crate::clock::clock::{parse_city, seconds_until_next_minute};
use crate::idotmatrix::transport::Transport;
use crate::render::render::render_world_clock;
use crate::render::image::{encode_png, SCREEN_SIZE};


#[derive(Parser, Debug)]
#[command(name = "idotmatrix", about = "World clock on a 64x64 iDotMatrix display")]
struct Args {
    /// City as CODE=ZONE, repeatable
    #[arg(long = "city")]
    cities: Vec<String>,
    /// Bluetooth MAC address of the display (auto-discovers if omitted)
    #[arg(long)]
    address: Option<String>,
    /// Display brightness (5-100)
    #[arg(long, value_parser = clap::value_parser!(u8).range(5..=100))]
    brightness: Option<u8>,
    /// Write the rendered PNG to a path and exit without Bluetooth
    #[arg(long)]
    preview: Option<PathBuf>,
    /// Test only one frame
    #[arg(long)]
    once: bool,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();
    
    let specs = if args.cities.is_empty() {
        vec![
            "ATH=Europe/Athens".to_string(),
            "BER=Europe/Berlin".to_string(),
            "VAN=America/Vancouver".to_string(),
            "SIN=Asia/Singapore".to_string(),
        ]
    } else {
        args.cities
    };

    let cities = specs.iter()
        .map(|s| parse_city(s))
        .collect::<Result<Vec<_>, _>>()
        .map_err(anyhow::Error::msg)?;

    if let Some(path) = args.preview {
        let now = Timestamp::now();
        let pixels = render_world_clock(&cities, now).map_err(anyhow::Error::msg)?;
        let png = encode_png(&pixels, SCREEN_SIZE, SCREEN_SIZE).context("encoding frame as PNG")?;
        std::fs::write(&path, &png).with_context(|| format!("writing {}", path.display()))?;
        println!("wrote {} ({} bytes)", path.display(), png.len());
        return Ok(());
    }


    let mut transport = Transport::connect(args.address.as_deref()).await?;
    if let Some(brightness) = args.brightness {
        transport.set_brightness(brightness).await?;
    }

    loop {
        let now = Timestamp::now();
        let pixels = render_world_clock(&cities, now).map_err(anyhow::Error::msg)?;
        let png = encode_png(&pixels, SCREEN_SIZE, SCREEN_SIZE).context("encoding frame as PNG")?;
    
        if let Err(err) = transport.upload_static_image(&png).await {
            eprintln!("upload failed: {err:#}; reconnecting");
            let _ = transport.disconnect().await;
            sleep(Duration::from_secs(60)).await;
            transport = Transport::connect(args.address.as_deref()).await?;
            if let Some(b) = args.brightness {
                transport.set_brightness(b).await?;
            }
            continue;
        }

        if args.once {
            break;
        }

        sleep(seconds_until_next_minute()).await;
    }

    transport.disconnect().await?;
    Ok(())
}
