/// RAII guard that gently ducks other Windows audio sessions while recording
/// and always restores their original volumes on `Drop`.
pub struct AudioDuckingGuard {
    #[cfg(windows)]
    restorations: Vec<(windows::Win32::Media::Audio::ISimpleAudioVolume, f32)>,
    #[cfg(windows)]
    com_initialized: bool,
}

// SAFETY: Guard is created and dropped on the same orchestrator thread or moved safely across tasks.
#[cfg(windows)]
unsafe impl Send for AudioDuckingGuard {}

impl AudioDuckingGuard {
    #[cfg(windows)]
    pub fn engage(duck_factor: f32) -> Self {
        use windows::core::Interface;
        use windows::Win32::Media::Audio::{
            eConsole, eRender, IAudioSessionControl2, IAudioSessionManager2, IMMDeviceEnumerator,
            ISimpleAudioVolume, MMDeviceEnumerator,
        };
        use windows::Win32::System::Com::{
            CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED,
        };

        let factor = duck_factor.clamp(0.05, 1.0);
        let mut restorations = Vec::new();
        let current_pid = std::process::id();

        unsafe {
            let com_initialized = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
            let enumerator: Result<IMMDeviceEnumerator, _> =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL);

            if let Ok(enumerator) = enumerator
                && let Ok(device) = enumerator.GetDefaultAudioEndpoint(eRender, eConsole)
                && let Ok(manager) = device.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None)
                && let Ok(sessions) = manager.GetSessionEnumerator()
                && let Ok(count) = sessions.GetCount()
            {
                for i in 0..count {
                    let Ok(control) = sessions.GetSession(i) else {
                        continue;
                    };
                    if let Ok(ctrl2) = control.cast::<IAudioSessionControl2>()
                        && let Ok(pid) = ctrl2.GetProcessId()
                        && pid == current_pid
                    {
                        continue;
                    }
                    let Ok(volume) = control.cast::<ISimpleAudioVolume>() else {
                        continue;
                    };
                    if let Ok(original) = volume.GetMasterVolume()
                        && original > 0.05
                    {
                        let target = (original * factor).clamp(0.05, original);
                        if volume.SetMasterVolume(target, std::ptr::null()).is_ok() {
                            restorations.push((volume, original));
                        }
                    }
                }
            }

            Self {
                restorations,
                com_initialized,
            }
        }
    }

    #[cfg(not(windows))]
    pub fn engage(_duck_factor: f32) -> Self {
        Self {}
    }
}

impl Drop for AudioDuckingGuard {
    fn drop(&mut self) {
        #[cfg(windows)]
        unsafe {
            for (volume, original) in self.restorations.drain(..) {
                let _ = volume.SetMasterVolume(original, std::ptr::null());
            }
            if self.com_initialized {
                windows::Win32::System::Com::CoUninitialize();
            }
        }
    }
}
