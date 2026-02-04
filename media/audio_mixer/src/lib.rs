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

//! A client interface for the SDV audio mixer service.
//!
//! Exposes audio volume controls to user applications.

use grpcio::{ChannelBuilder, EnvBuilder};
use sdv_audio_mixer_api::sdv_audio_mixer::{
    GetInputDevicesRequest, GetVolumeRequest, SetVolumeRequest,
};
use sdv_audio_mixer_api::sdv_audio_mixer_grpc::AudioMixerClient as GrpcAudioMixerClient;
use std::sync::Arc;

/// Description of the audio device used as input by the mixer.
#[derive(Debug)]
pub struct AudioInputDevice {
    /// Name of the audio device, in the format recognized by tinyalsa.
    /// For example, "hw:1,0".
    pub name: String,
    /// Number of channels supported by the audio device.
    pub num_channels: u32,
}

/// SDV audio mixer connection.
pub struct AudioMixerClient {
    sdv_audio_mixer: GrpcAudioMixerClient,
}

impl AudioMixerClient {
    /// Create an AudioMixerClient.
    pub fn new() -> Result<Self, std::io::Error> {
        // Must match the one used by the mixer service.
        let socket_path = "/dev/socket/sdv_audio_mixer";
        let env = Arc::new(EnvBuilder::new().build());
        let channel = ChannelBuilder::new(env).connect(&format!("unix:{socket_path}"));
        let sdv_audio_mixer = GrpcAudioMixerClient::new(channel);
        Ok(Self { sdv_audio_mixer })
    }

    /// Return all input devices handled by the audio mixer.
    pub fn get_input_devices(&self) -> Result<Vec<AudioInputDevice>, std::io::Error> {
        self.sdv_audio_mixer
            .get_input_devices(&GetInputDevicesRequest::new())
            .map(|res| {
                res.devices
                    .into_iter()
                    .map(|dev| AudioInputDevice { name: dev.name, num_channels: dev.num_channels })
                    .collect()
            })
            .map_err(std::io::Error::other)
    }

    /// Return volume of all channels of the audio device.
    pub fn get_volume(&self, device_name: &str) -> Result<Vec<u32>, std::io::Error> {
        self.sdv_audio_mixer
            .get_volume(&GetVolumeRequest {
                audio_device_name: device_name.to_string(),
                ..Default::default()
            })
            .map(|res| res.channel_volume_percent)
            .map_err(std::io::Error::other)
    }

    /// Set volume of one of the channels of the audio device.
    ///
    /// The channel number is in the range of 1..=num_channels.
    pub fn set_channel_volume(
        &self,
        device_name: &str,
        channel: u32,
        volume_percent: u32,
    ) -> Result<(), std::io::Error> {
        if channel == 0 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "0 is not a valid channel number".to_string(),
            ));
        }
        self.sdv_audio_mixer
            .set_volume(&SetVolumeRequest {
                audio_device_name: device_name.to_string(),
                channel,
                volume_percent,
                ..Default::default()
            })
            .map(|_| ())
            .map_err(std::io::Error::other)
    }

    /// Set volume of one of the channels of the audio device.
    pub fn set_volume(&self, device_name: &str, volume_percent: u32) -> Result<(), std::io::Error> {
        self.sdv_audio_mixer
            .set_volume(&SetVolumeRequest {
                audio_device_name: device_name.to_string(),
                volume_percent,
                ..Default::default()
            })
            .map(|_| ())
            .map_err(std::io::Error::other)
    }
}

#[test]
fn mixer_controls_get_input_devices() {
    let client = AudioMixerClient::new().unwrap();

    let devices = client.get_input_devices().unwrap();

    // We expect to provide 6 stereo devices by default.
    assert_eq!(devices.len(), 6);
    assert!(devices.iter().all(|dev| dev.num_channels == 2));
}

#[test]
fn mixer_controls_get_volume() {
    let client = AudioMixerClient::new().unwrap();
    let devices = client.get_input_devices().unwrap();
    // use a different device than for other tests
    let device = devices.first().unwrap().name.clone();

    let volume = client.get_volume(&device).unwrap();

    // Default volume = 100% on all channels
    assert_eq!(volume, vec![100, 100]);
}

#[test]
fn mixer_controls_get_volume_invalid_device() {
    let client = AudioMixerClient::new().unwrap();

    assert!(client.get_volume("this device does not exist").is_err());
}

#[test]
fn mixer_controls_set_volume() {
    let client = AudioMixerClient::new().unwrap();
    let devices = client.get_input_devices().unwrap();
    // use a different device than for other tests
    let device = devices.into_iter().nth(2).unwrap().name.clone();

    client.set_volume(&device, 50).unwrap();

    let volume = client.get_volume(&device).unwrap();
    assert_eq!(volume, vec![50, 50]);
}

#[test]
fn mixer_controls_set_volume_invalid_device() {
    let client = AudioMixerClient::new().unwrap();

    assert!(client.set_volume("this device does not exist", 50).is_err());
}

#[test]
fn mixer_controls_set_channel_volume() {
    let client = AudioMixerClient::new().unwrap();
    let devices = client.get_input_devices().unwrap();
    // use a different device than for get_volume test
    let device = devices.into_iter().nth(3).unwrap().name.clone();

    client.set_channel_volume(&device, 1, 10).unwrap();

    // Should only adjust the first channel
    let volume = client.get_volume(&device).unwrap();
    assert_eq!(volume, vec![10, 100]);
}

#[test]
fn mixer_controls_set_channel_volume_invalid_device() {
    let client = AudioMixerClient::new().unwrap();

    assert!(client.set_channel_volume("this device does not exist", 1, 10).is_err());
}

#[test]
fn mixer_controls_set_channel_volume_zeroth_channel_is_invalid() {
    let client = AudioMixerClient::new().unwrap();
    let devices = client.get_input_devices().unwrap();
    // use a different device than for get_volume test
    let device = devices.into_iter().nth(4).unwrap().name.clone();

    assert!(client.set_channel_volume(&device, 0, 10).is_err());
}
