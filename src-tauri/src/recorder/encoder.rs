use std::time::Duration;

use serde::Serialize;
use tauri::AppHandle;
use tauri_plugin_shell::ShellExt;
use tokio::time::timeout;

/// H.264 encoders we know how to configure, in the order we prefer to try
/// them: hardware encoders first (whichever GPU vendor is present), software
/// `libx264` last as a universal fallback so recording works on any machine.
const CANDIDATE_ENCODERS: &[EncoderKind] = &[
    EncoderKind::Nvenc,
    EncoderKind::Amf,
    EncoderKind::Qsv,
    EncoderKind::SoftwareX264,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum EncoderKind {
    Nvenc,
    Amf,
    Qsv,
    SoftwareX264,
}

impl EncoderKind {
    pub fn ffmpeg_name(self) -> &'static str {
        match self {
            EncoderKind::Nvenc => "h264_nvenc",
            EncoderKind::Amf => "h264_amf",
            EncoderKind::Qsv => "h264_qsv",
            EncoderKind::SoftwareX264 => "libx264",
        }
    }

    /// Extra encoder-specific args (beyond `-c:v <name>`) tuned for low
    /// latency, reasonable quality gameplay capture.
    pub fn extra_args(self) -> Vec<&'static str> {
        match self {
            EncoderKind::Nvenc => vec!["-preset", "p4", "-rc", "vbr", "-cq", "23"],
            EncoderKind::Amf => vec!["-quality", "balanced", "-rc", "vbr_latency"],
            EncoderKind::Qsv => vec!["-preset", "medium"],
            EncoderKind::SoftwareX264 => vec!["-preset", "veryfast", "-crf", "20"],
        }
    }
}

/// Determines the best encoder to use on this machine by actually running a
/// tiny test encode with each hardware candidate, rather than just checking
/// `ffmpeg -encoders`. A hardware encoder can be compiled into the FFmpeg
/// binary without the corresponding GPU/driver actually being present, so an
/// encoder is only trusted once it has successfully produced output.
pub async fn probe_best_encoder(app: &AppHandle) -> EncoderKind {
    for &candidate in CANDIDATE_ENCODERS {
        if candidate == EncoderKind::SoftwareX264 {
            // Always compiled in; used unconditionally as the final fallback.
            return candidate;
        }

        if test_encoder(app, candidate.ffmpeg_name()).await {
            return candidate;
        }
    }

    EncoderKind::SoftwareX264
}

async fn test_encoder(app: &AppHandle, encoder_name: &str) -> bool {
    let Ok(sidecar) = app.shell().sidecar("ffmpeg") else {
        return false;
    };

    let command = sidecar.args([
        "-hide_banner",
        "-loglevel",
        "error",
        "-f",
        "lavfi",
        "-i",
        "color=size=128x128:rate=5:duration=0.5",
        "-c:v",
        encoder_name,
        "-f",
        "null",
        "-",
    ]);

    match timeout(Duration::from_secs(8), command.output()).await {
        Ok(Ok(output)) => output.status.success(),
        _ => false,
    }
}
