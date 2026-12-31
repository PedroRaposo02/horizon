//! A film without sound that goes round, painted where somebody else wants it.
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Foundation::TypedEventHandler;
use windows::Graphics::DirectX::Direct3D11::IDirect3DSurface;
use windows::Media::Core::MediaSource;
use windows::Media::Playback::MediaPlayer;
use windows::Storage::StorageFile;
use windows::Win32::Graphics::Direct3D11::ID3D11Texture2D;
use windows::Win32::Graphics::Dxgi::IDXGISurface;
use windows::Win32::System::WinRT::Direct3D11::CreateDirect3D11SurfaceFromDXGISurface;

/// Not more pictures than one in this time: half of what a film of 60 a second has.
const PACE: Duration = Duration::from_millis(25);

pub struct Film {
    player: MediaPlayer,
    fresh: Arc<AtomicBool>,
}
impl Film {
    /// Waits for the file, so not for the thread that draws. `wake`: there is another picture.
    pub fn open(path: &str, wake: impl Fn() + Send + Sync + 'static) -> Result<Film> {
        let player = MediaPlayer::new()?;
        let fresh = Arc::new(AtomicBool::new(false));
        let f = Film { player, fresh: fresh.clone() };
        let p = &f.player;
        // Unknown to the media keys and to what shows the music.
        p.CommandManager()?.SetIsEnabled(false)?;
        p.SetIsMuted(true)?;
        p.SetIsLoopingEnabled(true)?;
        p.SetIsVideoFrameServerEnabled(true)?;
        let last = Mutex::new(None::<Instant>);
        p.VideoFrameAvailable(&TypedEventHandler::new(move |_, _| {
            let mut last = last.lock().unwrap();
            if last.is_none_or(|t| t.elapsed() >= PACE) {
                *last = Some(Instant::now());
                fresh.store(true, Relaxed);
                wake();
            }
            Ok(())
        }))?;
        let file = StorageFile::GetFileFromPathAsync(&HSTRING::from(path))?.join()?;
        p.SetSource(&MediaSource::CreateFromStorageFile(&file)?)?;
        p.Play()?;
        Ok(f)
    }
    /// The size of its pictures, once there is one.
    pub fn size(&self) -> Option<(u32, u32)> {
        let s = self.player.PlaybackSession().ok()?;
        Some((s.NaturalVideoWidth().ok()?, s.NaturalVideoHeight().ok()?)).filter(|s| s.0 > 0 && s.1 > 0)
    }
    /// Is there a picture that nobody has seen? Asked once.
    pub fn fresh(&self) -> bool {
        self.fresh.swap(false, Relaxed)
    }
    pub fn paint(&self, to: &ID3D11Texture2D) -> Result<()> {
        let to: IDirect3DSurface = unsafe { CreateDirect3D11SurfaceFromDXGISurface(&to.cast::<IDXGISurface>()?)? }.cast()?;
        self.player.CopyFrameToVideoSurface(&to)
    }
}
impl Drop for Film {
    fn drop(&mut self) {
        let _ = self.player.Close();
    }
}
