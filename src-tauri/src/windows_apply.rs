use std::fs;
use std::path::{Path, PathBuf};

use crate::image_meta::inspect_image;
use crate::models::WallpaperStyle;

#[cfg(windows)]
pub fn apply_desktop_wallpaper(
    path: &Path,
    style: WallpaperStyle,
    cache_dir: &Path,
) -> Result<(), String> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows::Win32::UI::WindowsAndMessaging::{
        SystemParametersInfoW, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE, SPI_SETDESKWALLPAPER,
    };
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;

    if !path.exists() {
        return Err(format!("Image file does not exist: {}", path.display()));
    }

    // Ensure the file passed to SystemParametersInfoW has a proper image extension
    // (extensionless Windows cache files work more reliably once normalized).
    let effective_path = if path.extension().is_none() {
        let meta = inspect_image(path)?;
        fs::create_dir_all(cache_dir).map_err(|e| format!("Failed to create cache dir: {e}"))?;
        let normalized = cache_dir.join(format!(
            "applied_desktop_{}.{}",
            &meta.sha256[..12],
            meta.ext
        ));
        fs::copy(path, &normalized).map_err(|e| format!("Failed to stage wallpaper copy: {e}"))?;
        normalized
    } else {
        path.to_path_buf()
    };

    let canonical = fs::canonicalize(&effective_path).unwrap_or(effective_path);
    let clean_str = canonical
        .to_string_lossy()
        .strip_prefix(r"\\?\")
        .map(str::to_string)
        .unwrap_or_else(|| canonical.to_string_lossy().into_owned());

    // Update WallpaperStyle & TileWallpaper in HKCU\Control Panel\Desktop
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (desktop_key, _) = hkcu
        .create_subkey("Control Panel\\Desktop")
        .map_err(|e| format!("Failed to open HKCU\\Control Panel\\Desktop: {e}"))?;
    let (style_val, tile_val) = style.to_registry_pair();
    desktop_key
        .set_value("WallpaperStyle", &style_val)
        .map_err(|e| format!("Failed to write WallpaperStyle: {e}"))?;
    desktop_key
        .set_value("TileWallpaper", &tile_val)
        .map_err(|e| format!("Failed to write TileWallpaper: {e}"))?;

    let wide: Vec<u16> = OsStr::new(&clean_str)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    unsafe {
        SystemParametersInfoW(
            SPI_SETDESKWALLPAPER,
            0,
            Some(wide.as_ptr() as *mut _),
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
        .map_err(|e| format!("SystemParametersInfoW(SPI_SETDESKWALLPAPER) failed: {e}"))?;
    }

    Ok(())
}

#[cfg(not(windows))]
pub fn apply_desktop_wallpaper(
    _path: &Path,
    _style: WallpaperStyle,
    _cache_dir: &Path,
) -> Result<(), String> {
    Err("Desktop wallpaper switching is only supported on Windows".to_string())
}

#[cfg(windows)]
pub fn apply_lock_screen(path: &Path, cache_dir: &Path) -> Result<(), String> {
    if !path.exists() {
        return Err(format!("Image file does not exist: {}", path.display()));
    }

    let effective_path: PathBuf = if path.extension().is_none() {
        let meta = inspect_image(path)?;
        fs::create_dir_all(cache_dir).map_err(|e| format!("Failed to create cache dir: {e}"))?;
        let normalized =
            cache_dir.join(format!("applied_lock_{}.{}", &meta.sha256[..12], meta.ext));
        fs::copy(path, &normalized)
            .map_err(|e| format!("Failed to stage lock screen copy: {e}"))?;
        normalized
    } else {
        path.to_path_buf()
    };

    let canonical = fs::canonicalize(&effective_path).unwrap_or(effective_path);
    let clean_str = canonical
        .to_string_lossy()
        .strip_prefix(r"\\?\")
        .map(str::to_string)
        .unwrap_or_else(|| canonical.to_string_lossy().into_owned());

    let handle = std::thread::spawn(move || -> Result<(), String> {
        use windows::core::HSTRING;
        use windows::Storage::StorageFile;
        use windows::System::UserProfile::LockScreen;
        use windows::Win32::System::WinRT::{RoInitialize, RO_INIT_MULTITHREADED};

        unsafe {
            let _ = RoInitialize(RO_INIT_MULTITHREADED);
        }

        let hpath = HSTRING::from(&clean_str);
        let file = StorageFile::GetFileFromPathAsync(&hpath)
            .map_err(|e| format!("StorageFile::GetFileFromPathAsync failed: {e}"))?
            .get()
            .map_err(|e| format!("Failed to open StorageFile ({clean_str}): {e}"))?;

        LockScreen::SetImageFileAsync(&file)
            .map_err(|e| format!("LockScreen::SetImageFileAsync failed: {e}"))?
            .get()
            .map_err(|e| {
                format!("Failed to apply Lock Screen (check Windows personalization policy): {e}")
            })?;

        Ok(())
    });

    handle
        .join()
        .map_err(|_| "Lock screen worker thread panicked".to_string())?
}

#[cfg(not(windows))]
pub fn apply_lock_screen(_path: &Path, _cache_dir: &Path) -> Result<(), String> {
    Err("Lock screen switching is only supported on Windows".to_string())
}

#[cfg(windows)]
pub fn set_auto_start(enabled: bool) -> Result<bool, String> {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (run_key, _) = hkcu
        .create_subkey("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Run")
        .map_err(|e| format!("Failed to open HKCU Run registry key: {e}"))?;

    if enabled {
        let exe = std::env::current_exe()
            .map_err(|e| format!("Failed to resolve current executable: {e}"))?;
        let cmd = format!("\"{}\"", exe.to_string_lossy());
        run_key
            .set_value("WallPick", &cmd)
            .map_err(|e| format!("Failed to set WallPick startup entry: {e}"))?;
        Ok(true)
    } else {
        match run_key.delete_value("WallPick") {
            Ok(()) => Ok(false),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(format!("Failed to remove WallPick startup entry: {e}")),
        }
    }
}

#[cfg(not(windows))]
pub fn set_auto_start(_enabled: bool) -> Result<bool, String> {
    Ok(false)
}

#[cfg(windows)]
pub fn reveal_in_explorer(target: &str) -> Result<(), String> {
    let p = Path::new(target);
    if !p.exists() {
        return Err(format!("Path does not exist: {target}"));
    }
    if p.is_dir() {
        std::process::Command::new("explorer.exe")
            .arg(p)
            .spawn()
            .map_err(|e| format!("Failed to launch explorer: {e}"))?;
    } else {
        std::process::Command::new("explorer.exe")
            .arg(format!("/select,{}", p.to_string_lossy()))
            .spawn()
            .map_err(|e| format!("Failed to launch explorer: {e}"))?;
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn reveal_in_explorer(_target: &str) -> Result<(), String> {
    Err("Reveal in Explorer is only supported on Windows".to_string())
}
