// Copyright 2024 Google LLC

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
        let channel = ChannelBuilder::new(env).connect(&format!("unix:{}", socket_path));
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
