use std::collections::HashMap;
use std::error::Error;
use std::fmt::{Display, Formatter};

#[derive(Debug, Clone, PartialEq)]
pub struct PlaySoundRequest {
    pub sound_id: String,
    pub channel: String,
    pub volume: f32,
    pub looping: bool,
}

pub trait AudioBackend: Send + Sync {
    fn play(&self, request: &PlaySoundRequest, effective_volume: f32) -> Result<(), String>;

    fn stop_all(&self) -> Result<(), String> {
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AudioError {
    EmptyChannel,
    EmptySoundId,
    InvalidVolume,
    UnknownChannel(String),
    MissingBackend,
    Backend(String),
}

impl Display for AudioError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyChannel => write!(formatter, "audio channel name cannot be empty"),
            Self::EmptySoundId => write!(formatter, "sound ID cannot be empty"),
            Self::InvalidVolume => write!(formatter, "audio volume must be finite and in [0, 1]"),
            Self::UnknownChannel(name) => {
                write!(formatter, "audio channel {name:?} does not exist")
            }
            Self::MissingBackend => write!(formatter, "no audio backend is configured"),
            Self::Backend(error) => write!(formatter, "audio backend failed: {error}"),
        }
    }
}

impl Error for AudioError {}

#[derive(Debug, Clone, Copy)]
struct Channel {
    volume: f32,
    muted: bool,
}

pub struct AudioMixer {
    master_volume: f32,
    master_muted: bool,
    channels: HashMap<String, Channel>,
    backend: Option<Box<dyn AudioBackend>>,
}

impl Default for AudioMixer {
    fn default() -> Self {
        Self::new(None)
    }
}

impl AudioMixer {
    pub fn new(backend: Option<Box<dyn AudioBackend>>) -> Self {
        Self {
            master_volume: 1.0,
            master_muted: false,
            channels: HashMap::from([
                (
                    "sfx".into(),
                    Channel {
                        volume: 1.0,
                        muted: false,
                    },
                ),
                (
                    "music".into(),
                    Channel {
                        volume: 0.8,
                        muted: false,
                    },
                ),
            ]),
            backend,
        }
    }

    pub fn create_channel(
        &mut self,
        name: impl Into<String>,
        volume: f32,
        muted: bool,
    ) -> Result<(), AudioError> {
        let name = name.into();
        validate_volume(volume)?;
        if name.trim().is_empty() {
            return Err(AudioError::EmptyChannel);
        }
        self.channels.insert(name, Channel { volume, muted });
        Ok(())
    }

    pub fn set_master_volume(&mut self, volume: f32) -> Result<(), AudioError> {
        validate_volume(volume)?;
        self.master_volume = volume;
        Ok(())
    }

    pub fn set_channel_volume(&mut self, channel: &str, volume: f32) -> Result<(), AudioError> {
        validate_volume(volume)?;
        let channel = self
            .channels
            .get_mut(channel)
            .ok_or_else(|| AudioError::UnknownChannel(channel.into()))?;
        channel.volume = volume;
        Ok(())
    }

    pub fn set_channel_muted(&mut self, channel: &str, muted: bool) -> Result<(), AudioError> {
        let channel = self
            .channels
            .get_mut(channel)
            .ok_or_else(|| AudioError::UnknownChannel(channel.into()))?;
        channel.muted = muted;
        Ok(())
    }

    pub fn effective_volume(&self, channel: &str, local_volume: f32) -> Result<f32, AudioError> {
        validate_volume(local_volume)?;
        let channel = self
            .channels
            .get(channel)
            .ok_or_else(|| AudioError::UnknownChannel(channel.into()))?;
        if self.master_muted || channel.muted {
            return Ok(0.0);
        }
        Ok(self.master_volume * channel.volume * local_volume)
    }

    pub fn play(&self, request: &PlaySoundRequest) -> Result<(), AudioError> {
        if request.sound_id.trim().is_empty() {
            return Err(AudioError::EmptySoundId);
        }
        let volume = self.effective_volume(&request.channel, request.volume)?;
        let backend = self.backend.as_ref().ok_or(AudioError::MissingBackend)?;
        backend.play(request, volume).map_err(AudioError::Backend)
    }

    pub fn stop_all(&self) -> Result<(), AudioError> {
        if let Some(backend) = &self.backend {
            backend.stop_all().map_err(AudioError::Backend)?;
        }
        Ok(())
    }
}

fn validate_volume(volume: f32) -> Result<(), AudioError> {
    if !volume.is_finite() || !(0.0..=1.0).contains(&volume) {
        return Err(AudioError::InvalidVolume);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{AudioBackend, AudioError, AudioMixer, PlaySoundRequest};
    use std::sync::{Arc, Mutex};

    struct RecordingBackend(Arc<Mutex<Vec<f32>>>);

    impl AudioBackend for RecordingBackend {
        fn play(&self, _request: &PlaySoundRequest, effective_volume: f32) -> Result<(), String> {
            self.0.lock().unwrap().push(effective_volume);
            Ok(())
        }
    }

    #[test]
    fn mixes_master_channel_and_local_volume() {
        let calls = Arc::new(Mutex::new(Vec::new()));
        let mixer = AudioMixer::new(Some(Box::new(RecordingBackend(Arc::clone(&calls)))));
        let request = PlaySoundRequest {
            sound_id: "click".into(),
            channel: "sfx".into(),
            volume: 0.5,
            looping: false,
        };
        mixer.play(&request).unwrap();
        assert_eq!(calls.lock().unwrap().as_slice(), &[0.5]);
    }

    #[test]
    fn reports_missing_backend_and_invalid_channels() {
        let mixer = AudioMixer::default();
        assert_eq!(
            mixer.play(&PlaySoundRequest {
                sound_id: "click".into(),
                channel: "sfx".into(),
                volume: 1.0,
                looping: false,
            }),
            Err(AudioError::MissingBackend)
        );
        assert_eq!(
            mixer.effective_volume("unknown", 1.0),
            Err(AudioError::UnknownChannel("unknown".into()))
        );
    }
}
