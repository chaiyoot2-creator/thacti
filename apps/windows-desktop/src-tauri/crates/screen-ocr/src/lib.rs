use std::io::Cursor;
use std::time::Duration;

use image::{ImageFormat, RgbaImage};
use serde::Serialize;
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum ScreenOcrError {
    #[error("Screen capture failed: {0}")]
    CaptureFailed(String),
    #[error("Image decode/encode error: {0}")]
    Image(#[from] image::ImageError),
    #[error("Isolated WinRT OCR failed: {0}")]
    OcrFailed(String),
    #[error("Isolated WinRT OCR timed out")]
    OcrTimeout,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScreenAnalysisResult {
    pub ocr_text: String,
    pub qr_codes: Vec<String>,
    pub width: u32,
    pub height: u32,
}

/// Pure-Rust local QR code decoding from PNG bytes using `rqrr`.
pub fn decode_qr_codes_from_png(png_bytes: &[u8]) -> Result<Vec<String>, ScreenOcrError> {
    let img = image::load_from_memory(png_bytes)?.to_luma8();
    let mut prepared = rqrr::PreparedImage::prepare(img);
    let grids = prepared.detect_grids();
    let mut decoded = Vec::new();
    for grid in grids {
        if let Ok((_meta, content)) = grid.decode()
            && !content.trim().is_empty()
        {
            decoded.push(content);
        }
    }
    Ok(decoded)
}

/// Capture the primary Windows display into PNG bytes entirely in RAM via Win32 GDI.
#[cfg(windows)]
pub fn capture_primary_screen_png() -> Result<(Vec<u8>, u32, u32), ScreenOcrError> {
    use std::ffi::c_void;
    use windows::Win32::Graphics::Gdi::{
        BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, GetDC,
        GetDIBits, ReleaseDC, SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS,
        SRCCOPY,
    };
    use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};

    unsafe {
        let width = GetSystemMetrics(SM_CXSCREEN);
        let height = GetSystemMetrics(SM_CYSCREEN);
        if width <= 0 || height <= 0 {
            return Err(ScreenOcrError::CaptureFailed(
                "Invalid primary monitor dimensions".to_string(),
            ));
        }

        let hdc_screen = GetDC(None);
        if hdc_screen.is_invalid() {
            return Err(ScreenOcrError::CaptureFailed("GetDC failed".to_string()));
        }

        let hdc_mem = CreateCompatibleDC(hdc_screen);
        let hbitmap = CreateCompatibleBitmap(hdc_screen, width, height);
        let old_obj = SelectObject(hdc_mem, hbitmap);

        let blit_ok = BitBlt(hdc_mem, 0, 0, width, height, hdc_screen, 0, 0, SRCCOPY).is_ok();

        let mut bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                biHeight: -height, // top-down DIB
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };

        let mut bgra = vec![0u8; (width as usize) * (height as usize) * 4];
        let lines = if blit_ok {
            GetDIBits(
                hdc_mem,
                hbitmap,
                0,
                height as u32,
                Some(bgra.as_mut_ptr() as *mut c_void),
                &mut bmi,
                DIB_RGB_COLORS,
            )
        } else {
            0
        };

        SelectObject(hdc_mem, old_obj);
        let _ = DeleteObject(hbitmap);
        let _ = DeleteDC(hdc_mem);
        let _ = ReleaseDC(None, hdc_screen);

        if !blit_ok || lines == 0 {
            return Err(ScreenOcrError::CaptureFailed(
                "BitBlt / GetDIBits failed".to_string(),
            ));
        }

        // Convert BGRA -> RGBA in place
        for px in bgra.as_chunks_mut::<4>().0 {
            px.swap(0, 2);
            px[3] = 255;
        }

        let rgba_img = RgbaImage::from_raw(width as u32, height as u32, bgra)
            .ok_or_else(|| ScreenOcrError::CaptureFailed("Failed to build RGBA image".to_string()))?;

        let mut out = Cursor::new(Vec::new());
        rgba_img.write_to(&mut out, ImageFormat::Png)?;
        Ok((out.into_inner(), width as u32, height as u32))
    }
}

#[cfg(not(windows))]
pub fn capture_primary_screen_png() -> Result<(Vec<u8>, u32, u32), ScreenOcrError> {
    Err(ScreenOcrError::CaptureFailed(
        "Screen capture is only supported on Windows".to_string(),
    ))
}

/// Run Windows WinRT `Windows.Media.Ocr.OcrEngine` in an isolated short-lived subprocess
/// with a strict 10-second timeout so a hanging WinRT engine can never freeze Thacti.
#[cfg(windows)]
pub async fn run_isolated_winrt_ocr(png_bytes: &[u8]) -> Result<String, ScreenOcrError> {
    let temp_path = std::env::temp_dir().join(format!("thacti_ocr_{}.png", Uuid::now_v7()));
    tokio::fs::write(&temp_path, png_bytes)
        .await
        .map_err(|e| ScreenOcrError::OcrFailed(e.to_string()))?;

    let path_str = temp_path.to_string_lossy().replace('\'', "''");
    let script = format!(
        r#"
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Runtime.WindowsRuntime
$null = [Windows.Storage.StorageFile, Windows.Storage, ContentType=WindowsRuntime]
$null = [Windows.Graphics.Imaging.BitmapDecoder, Windows.Graphics.Imaging, ContentType=WindowsRuntime]
$null = [Windows.Media.Ocr.OcrEngine, Windows.Foundation, ContentType=WindowsRuntime]
function Await($WinRtTask, $ResultType) {{
    $asTaskGeneric = ([System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object {{ $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1' }})[0]
    $asTask = $asTaskGeneric.MakeGenericMethod($ResultType)
    $netTask = $asTask.Invoke($null, @($WinRtTask))
    $netTask.Wait(-1) | Out-Null
    return $netTask.Result
}}
$file = Await ([Windows.Storage.StorageFile]::GetFileFromPathAsync('{path_str}')) ([Windows.Storage.StorageFile])
$stream = Await ($file.OpenAsync([Windows.Storage.FileAccessMode]::Read)) ([Windows.Storage.Streams.IRandomAccessStream])
$decoder = Await ([Windows.Graphics.Imaging.BitmapDecoder]::CreateAsync($stream)) ([Windows.Graphics.Imaging.BitmapDecoder])
$bitmap = Await ($decoder.GetSoftwareBitmapAsync()) ([Windows.Graphics.Imaging.SoftwareBitmap])
$engine = [Windows.Media.Ocr.OcrEngine]::TryCreateFromUserProfileLanguages()
if ($null -eq $engine) {{ throw 'No Windows OCR language pack installed' }}
$result = Await ($engine.RecognizeAsync($bitmap)) ([Windows.Media.Ocr.OcrResult])
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
Write-Output $result.Text
"#
    );

    let fut = tokio::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", &script])
        .output();

    let output = tokio::time::timeout(Duration::from_secs(10), fut).await;
    let _ = tokio::fs::remove_file(&temp_path).await;

    let out = output
        .map_err(|_| ScreenOcrError::OcrTimeout)?
        .map_err(|e| ScreenOcrError::OcrFailed(e.to_string()))?;

    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(ScreenOcrError::OcrFailed(stderr));
    }

    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

#[cfg(not(windows))]
pub async fn run_isolated_winrt_ocr(_png_bytes: &[u8]) -> Result<String, ScreenOcrError> {
    Err(ScreenOcrError::OcrFailed(
        "WinRT OCR is only supported on Windows".to_string(),
    ))
}

pub async fn capture_and_analyze_primary_screen() -> Result<ScreenAnalysisResult, ScreenOcrError> {
    let (png_bytes, width, height) = capture_primary_screen_png()?;
    let qr_codes = decode_qr_codes_from_png(&png_bytes).unwrap_or_default();
    let ocr_text = run_isolated_winrt_ocr(&png_bytes).await.unwrap_or_default();
    Ok(ScreenAnalysisResult {
        ocr_text,
        qr_codes,
        width,
        height,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageBuffer, Luma};
    use qrcode::QrCode;

    #[test]
    fn decodes_local_qr_code_from_png_bytes() {
        let code = QrCode::new(b"https://thacti.local/demo-qr").expect("qr");
        let matrix_w = code.width();
        let scale = 6usize;
        let border = 4usize;
        let dim = ((matrix_w + border * 2) * scale) as u32;

        let mut img: ImageBuffer<Luma<u8>, Vec<u8>> = ImageBuffer::from_pixel(dim, dim, Luma([255u8]));
        for y in 0..matrix_w {
            for x in 0..matrix_w {
                if code[(x, y)] == qrcode::Color::Dark {
                    for dy in 0..scale {
                        for dx in 0..scale {
                            let px = ((x + border) * scale + dx) as u32;
                            let py = ((y + border) * scale + dy) as u32;
                            img.put_pixel(px, py, Luma([0u8]));
                        }
                    }
                }
            }
        }

        let mut png = Cursor::new(Vec::new());
        img.write_to(&mut png, ImageFormat::Png).expect("encode png");
        let decoded = decode_qr_codes_from_png(&png.into_inner()).expect("decode qr");
        assert_eq!(decoded, vec!["https://thacti.local/demo-qr".to_string()]);
    }
}
