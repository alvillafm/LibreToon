//! Bounded microphone capture; input devices and their streams stay on a worker thread.
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicU32, Ordering},
    mpsc,
};
use std::time::{Duration, Instant};
pub(crate) enum Event {
    Ready(String),
    Warning(String),
    Finished(Vec<u8>),
}
pub(crate) struct Recorder {
    pub start: usize,
    pub stopping: bool,
    pub clock: Option<Instant>,
    pub device: String,
    pub peak: Arc<AtomicU32>,
    stop: mpsc::Sender<()>,
    pub receive: mpsc::Receiver<Result<Event, String>>,
}
impl Drop for Recorder {
    fn drop(&mut self) {
        let _ = self.stop.send(());
    }
}
impl Recorder {
    pub fn start(start: usize, ctx: eframe::egui::Context) -> Self {
        let (stop, commands) = mpsc::channel();
        let (send, receive) = mpsc::sync_channel(3);
        let peak = Arc::new(AtomicU32::new(0));
        let meter = peak.clone();
        std::thread::spawn(move || {
            let result = capture(commands, &send, &meter, &ctx);
            let _ = send.send(result.map(Event::Finished));
            ctx.request_repaint();
        });
        Self {
            start,
            stopping: false,
            clock: None,
            device: "Opening microphone…".into(),
            peak,
            stop,
            receive,
        }
    }
    pub fn stop(&self) {
        let _ = self.stop.send(());
    }
}
fn capture(
    commands: mpsc::Receiver<()>,
    send: &mpsc::SyncSender<Result<Event, String>>,
    peak: &Arc<AtomicU32>,
    ctx: &eframe::egui::Context,
) -> Result<Vec<u8>, String> {
    let device = cpal::default_host()
        .default_input_device()
        .ok_or("No microphone found. Choose an input device in your system sound settings.")?;
    let config = device
        .default_input_config()
        .map_err(|e| format!("Cannot open microphone: {e}"))?;
    let rate = config.sample_rate().0;
    let channels = usize::from(config.channels());
    let limit = (rate as usize * 600).min((crate::media::ASSET_LIMIT - 44) / 2); // Ten minutes of mono PCM, bounded independently of input channel count.
    let samples = Arc::new(Mutex::new(Vec::<i16>::new()));
    let failure = Arc::new(Mutex::new(None::<String>));
    let error = {
        let f = failure.clone();
        move |e: cpal::StreamError| {
            *f.lock().unwrap() = Some(e.to_string());
        }
    };
    let buffer = samples.clone();
    let meter = peak.clone();
    let config_stream: cpal::StreamConfig = config.clone().into();
    let stream=match config.sample_format(){
        cpal::SampleFormat::F32=>device.build_input_stream(&config_stream,move|data:&[f32],_|append(data,channels,limit,&buffer,&meter,|v|if v.is_finite(){v.clamp(-1.,1.)}else{0.}),error,None),
        cpal::SampleFormat::I16=>device.build_input_stream(&config_stream,move|data:&[i16],_|append(data,channels,limit,&buffer,&meter,|v|v as f32/32768.),error,None),
        cpal::SampleFormat::U16=>device.build_input_stream(&config_stream,move|data:&[u16],_|append(data,channels,limit,&buffer,&meter,|v|(v as f32-32768.)/32768.),error,None),
        format=>return Err(format!("Unsupported microphone format: {format}. Select a PCM input device in system sound settings.")),
    }.map_err(|e|format!("Cannot record microphone: {e}. Check microphone permissions in system settings."))?;
    stream
        .play()
        .map_err(|e| format!("Cannot start microphone: {e}"))?;
    let _ = send.send(Ok(Event::Ready(
        device.name().unwrap_or_else(|_| "Microphone".into()),
    )));
    ctx.request_repaint();
    loop {
        if commands.recv_timeout(Duration::from_millis(20)) != Err(mpsc::RecvTimeoutError::Timeout)
        {
            break;
        }
        if samples.lock().unwrap().len() >= limit {
            break;
        }
        if let Some(error) = failure.lock().unwrap().take() {
            let _ = send.send(Ok(Event::Warning(format!(
                "Microphone disconnected: {error}. The recorded portion was kept."
            ))));
            break;
        }
    }
    drop(stream);
    let mut buffer = samples.lock().unwrap();
    if buffer.is_empty() {
        return Err(
            "The microphone returned no audio. Check input permissions and your recording device."
                .into(),
        );
    }
    Ok(wav(rate, &std::mem::take(&mut *buffer)))
}
fn append<T: Copy>(
    data: &[T],
    channels: usize,
    limit: usize,
    buffer: &Mutex<Vec<i16>>,
    peak: &AtomicU32,
    convert: impl Fn(T) -> f32,
) {
    let mut samples = buffer.lock().unwrap();
    let remaining = limit.saturating_sub(samples.len());
    let mut maximum = 0_f32;
    for frame in data.chunks_exact(channels.max(1)).take(remaining) {
        let value = frame.iter().copied().map(&convert).sum::<f32>() / channels.max(1) as f32;
        maximum = maximum.max(value.abs());
        samples.push((value.clamp(-1., 1.) * 32767.).round() as i16);
    }
    peak.store(maximum.to_bits(), Ordering::Relaxed);
}
fn wav(rate: u32, samples: &[i16]) -> Vec<u8> {
    let size = (samples.len() * 2) as u32;
    let mut data = Vec::with_capacity(size as usize + 44);
    data.extend(b"RIFF");
    data.extend((size + 36).to_le_bytes());
    data.extend(b"WAVEfmt ");
    data.extend(16_u32.to_le_bytes());
    data.extend(1_u16.to_le_bytes());
    data.extend(1_u16.to_le_bytes());
    data.extend(rate.to_le_bytes());
    data.extend((rate * 2).to_le_bytes());
    data.extend(2_u16.to_le_bytes());
    data.extend(16_u16.to_le_bytes());
    data.extend(b"data");
    data.extend(size.to_le_bytes());
    for sample in samples {
        data.extend(sample.to_le_bytes());
    }
    data
}
impl crate::Editor {
    pub(crate) fn add_storyboard_audio_track(&mut self) {
        if !self.storyboard_active() || self.doc.extras.media.tracks.len() >= 100 {
            return;
        }
        self.checkpoint();
        let name = format!("Audio {}", self.doc.extras.media.tracks.len() + 1);
        self.doc
            .extras
            .media
            .tracks
            .push(crate::media::empty_audio_track(name));
        self.recover();
    }
    pub(crate) fn toggle_storyboard_recording(&mut self, ctx: &eframe::egui::Context) {
        if !self.storyboard_active() {
            return;
        }
        if let Some(recording) = &mut self.storyboard.recording {
            if !recording.stopping {
                recording.stopping = true;
                recording.stop();
            }
        } else {
            self.playing = false;
            self.storyboard.recording = Some(Recorder::start(self.frame, ctx.clone()));
        }
    }

    pub(crate) fn poll_storyboard_recording(&mut self) {
        let event = self
            .storyboard
            .recording
            .as_ref()
            .and_then(|r| match r.receive.try_recv() {
                Ok(event) => Some(event),
                Err(mpsc::TryRecvError::Empty) => None,
                Err(mpsc::TryRecvError::Disconnected) => {
                    Some(Err("Microphone recording stopped unexpectedly.".into()))
                }
            });
        match event {
            Some(Ok(Event::Ready(name))) => {
                if let Some(r) = &mut self.storyboard.recording {
                    r.device = name;
                    r.clock = Some(Instant::now());
                }
            }
            Some(Ok(Event::Finished(bytes))) => {
                let start = self.storyboard.recording.take().unwrap().start;
                self.commit_storyboard_voice(start, bytes);
            }
            Some(Ok(Event::Warning(error))) => {
                self.status = error;
            }
            Some(Err(error)) => {
                self.storyboard.recording = None;
                self.status = error;
            }
            None => {}
        }
        if let Some(r) = &self.storyboard.recording
            && let Some(clock) = r.clock
        {
            self.frame = (r.start + (clock.elapsed().as_secs_f32() * self.doc.fps as f32) as usize)
                .min(self.doc.layers[0].frames.len() - 1);
        }
    }
    pub(crate) fn finish_storyboard_recording(&mut self) {
        let Some(r) = self.storyboard.recording.take() else {
            return;
        };
        r.stop();
        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            match r
                .receive
                .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            {
                Ok(Ok(Event::Ready(_))) => continue,
                Ok(Ok(Event::Warning(error))) => {
                    self.status = error;
                    continue;
                }
                Ok(Ok(Event::Finished(bytes))) => {
                    self.commit_storyboard_voice(r.start, bytes);
                    break;
                }
                Ok(Err(error)) => {
                    self.status = error;
                    break;
                }
                Err(_) => {
                    self.status = "The microphone did not stop in time.".into();
                    break;
                }
            }
        }
    }
    fn commit_storyboard_voice(&mut self, start: usize, bytes: Vec<u8>) {
        let Some(asset) = crate::media::imported_audio(bytes, "Voice recording.wav".into()) else {
            self.status = "Could not read microphone recording.".into();
            return;
        };
        if !self.doc.extras.media.can_add(&asset) {
            self.status = "Recording exceeds the supported resource size.".into();
            return;
        }
        let Some(track) = crate::media::imported_sound_track(
            "Voice".into(),
            vec![(&asset, start, 0, 10000 - start)],
            self.doc.fps,
        ) else {
            return;
        };
        let frames = crate::media::audio_asset_frames(&asset, self.doc.fps);
        let total = self.doc.layers[0].frames.len();
        if start + frames > total {
            let data = self.doc.extras.storyboard.as_ref().unwrap().clone();
            let mut panels = data.panels.to_vec();
            panels.last_mut().unwrap().duration += (start + frames).min(10000) - total;
            self.rebuild_storyboard_named(
                panels,
                (0..data.panels.len()).map(Some).collect(),
                data.scene_names.to_vec(),
            );
        } else {
            self.checkpoint();
        }
        self.doc.extras.media.assets.push(asset);
        self.doc.extras.media.tracks.push(track);
        self.status = format!(
            "{} · {} {} · {}",
            crate::i18n::tr("Voice take added to a new audio track"),
            crate::i18n::tr("from frame"),
            start + 1,
            crate::i18n::tr(if start + frames > total {
                "The last panel was extended to fit the recording."
            } else {
                "Panel timing is unchanged."
            })
        );
        self.recover();
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn voice_take_extends_animatic_and_undo_restores_all_tracks() {
        let mut e = crate::Editor::new(&eframe::CreationContext::_new_kittest(
            eframe::egui::Context::default(),
        ));
        e.doc = crate::fresh_document();
        e.studio.prefs.saving.enabled = false;
        e.enter_storyboard();
        e.commit_storyboard_voice(20, wav(8000, &vec![4000; 8000]));
        assert_eq!(e.doc.layers[0].frames.len(), 44);
        assert!(e.status.contains(crate::i18n::tr(
            "The last panel was extended to fit the recording."
        )));
        assert_eq!(e.doc.extras.media.tracks.len(), 1);
        let root = e.project_document();
        root.validate().unwrap();
        let saved =
            crate::native_project::decode_if_native(&crate::native_project::encode(&root).unwrap())
                .unwrap()
                .unwrap();
        assert_eq!(saved.extras.storyboard.as_ref().unwrap().audio.len(), 1);
        e.history(false);
        assert_eq!(e.doc.layers[0].frames.len(), 24);
        assert!(e.doc.extras.media.tracks.is_empty());
        e.exit_storyboard();
        assert_eq!(e.doc.layers[0].frames.len(), 24);
    }
    #[test]
    fn capture_downmix_is_bounded_and_wav_is_importable() {
        let samples = Mutex::new(Vec::new());
        let peak = AtomicU32::new(0);
        append(
            &[1_f32, 0., 0.5, 0.5, -1., -1.],
            2,
            2,
            &samples,
            &peak,
            |v| v,
        );
        let data = wav(48000, &samples.lock().unwrap());
        assert_eq!(data.len(), 48);
        assert_eq!(samples.lock().unwrap().len(), 2);
        assert!(crate::media::imported_audio(data, "voice.wav".into()).is_some());
    }
}
