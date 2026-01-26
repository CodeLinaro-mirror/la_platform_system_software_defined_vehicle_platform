// Copyright (C) 2026 The Android Open Source Project
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! A command line tool for manual testing of mixer volume controls.

use anyhow::Result;
use clap::Parser;

use sdv_audio_mixer_client::AudioMixerClient;

#[derive(clap::Subcommand)]
enum Command {
    /// List mixer input devices
    GetDevices,
    /// Get the volume of all channels of a mixer input device
    GetVolume {
        #[arg(short, long, help = "Device ID, as returned by get-devices")]
        device: String,
    },
    /// Set the volume of one or all channels of an mixer input device
    SetVolume {
        #[arg(short, long, help = "Device ID, as returned by get-devices")]
        device: String,
        #[arg(short, long, help = "Channel number, 1-indexed; if 0 or unset change all channels")]
        channel: Option<u32>,
        #[arg(short, long, help = "Volume, in percent. Setting to >100 boosts the input volume")]
        volume_percent: u32,
    },
}

#[derive(clap::Parser)]
struct Args {
    #[clap(subcommand)]
    command: Command,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let client = AudioMixerClient::new()?;

    match args.command {
        Command::GetDevices => println!("{:#?}", client.get_input_devices()?),
        Command::GetVolume { device } => println!("{:#?}", client.get_volume(&device)?),
        Command::SetVolume { device, channel, volume_percent } => {
            if let Some(channel) = channel {
                client.set_channel_volume(&device, channel, volume_percent)?;
            } else {
                client.set_volume(&device, volume_percent)?;
            }
        }
    }

    Ok(())
}
