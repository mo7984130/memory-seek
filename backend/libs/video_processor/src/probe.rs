use std::{
    collections::HashSet,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::Arc,
};
use tokio::process::Command as TokioCommand;

use crate::error::{VResult, VideoProcessorError};

/// 当前转码参数所需的最低版本ffmpeg
/// 'libsvtav1' 从 ffmpeg 4.4 开始提供
pub const DEFAULT_REQUIRMENTS: FfmpegRequirements = FfmpegRequirements {
    min_version: (4, 4),
    encoders: &["libsvtav1", "aac"],
};

#[derive(Debug, Clone, Copy)]
pub struct FfmpegRequirements {
    pub min_version: (u32, u32),
    pub encoders: &'static [&'static str],
}

/// 已探测通过的 ffmpeg 可执行文件及其能力信息。
#[derive(Clone)]
pub struct Ffmpeg {
    inner: Arc<Inner>,
}
struct Inner {
    path: PathBuf,
    /// `None` 表示开发版（`N-...` / `git...`），按新版处理。
    version: Option<(u32, u32)>,
    encoders: HashSet<String>,
}

impl Ffmpeg {
    /// 同步探测 ffmpeg：执行 `-version` 和 `-encoders`，检查版本和所需编码器。
    ///
    /// 探测使用 `std::process::Command`，适合在同步初始化流程中调用。
    pub fn probe(path: impl AsRef<Path>, requirements: &FfmpegRequirements) -> VResult<Self> {
        let path = path.as_ref().to_path_buf();
        if path.as_os_str().is_empty() {
            return Err(VideoProcessorError::Probe("ffmpeg 路径不能为空".to_owned()));
        }

        let version_text = run_sync(&path, "-version")?;
        let version = parse_version(&version_text).ok_or_else(|| {
            VideoProcessorError::Probe(format!("无法解析 ffmpeg 版本输出: {}", path.display()))
        })?;

        if let Some(found) = version {
            if found < requirements.min_version {
                return Err(VideoProcessorError::VersionTooOld {
                    found: format!("{}.{}", found.0, found.1),
                    required: format!(
                        "{}.{}",
                        requirements.min_version.0, requirements.min_version.1
                    ),
                });
            }
        }

        let encoders = if requirements.encoders.is_empty() {
            HashSet::new()
        } else {
            parse_encoders(&run_sync(&path, "-encoders")?)
        };

        for name in requirements.encoders {
            if !encoders.contains(*name) {
                return Err(VideoProcessorError::MissingEncoder((*name).to_owned()));
            }
        }

        Ok(Self {
            inner: Arc::new(Inner {
                path,
                version,
                encoders,
            }),
        })
    }

    pub fn path(&self) -> &Path {
        &self.inner.path
    }

    pub fn version(&self) -> Option<(u32, u32)> {
        self.inner.version
    }

    pub fn encoders(&self) -> &HashSet<String> {
        &self.inner.encoders
    }

    pub fn has_encoder(&self, name: &str) -> bool {
        self.inner.encoders.contains(name)
    }

    /// 异步执行一次 ffmpeg 转码。
    ///
    /// 统一处理：失败时截取 stderr 尾部、丢弃时终止子进程、独立进程组、空 stdin。
    pub async fn run(&self, args: &[String]) -> VResult<()> {
        let mut cmd = TokioCommand::new(&self.path());
        cmd.args(args);
        cmd.kill_on_drop(true);
        #[cfg(unix)]
        cmd.process_group(0);
        cmd.stdin(Stdio::null());

        let output = cmd
            .output()
            .await
            .map_err(|source| VideoProcessorError::Spawn {
                path: self.path().to_owned(),
                source,
            })?;

        if !output.status.success() {
            return Err(VideoProcessorError::Ffmpeg(format!(
                "退出码 {:?}: {}",
                output.status.code(),
                stderr_tail(&output.stderr, 8)
            )));
        }
        Ok(())
    }
}

fn run_sync(path: &Path, arg: &str) -> VResult<String> {
    let output = Command::new(path)
        .args(["-hide_banner", arg])
        .stdin(Stdio::null())
        .output()
        .map_err(|source| VideoProcessorError::Spawn {
            path: path.to_path_buf(),
            source,
        })?;

    if !output.status.success() {
        return Err(VideoProcessorError::Probe(format!(
            "ffmpeg {arg} 失败 (退出码 {:?}): {}",
            output.status.code(),
            stderr_tail(&output.stderr, 4)
        )));
    }

    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// 解析 `ffmpeg -version` 输出的第一行。
///
/// 返回 `Some(Some((major, minor)))` 表示正式版本，`Some(None)` 表示开发版，`None` 表示无法解析。
pub fn parse_version(text: &str) -> Option<Option<(u32, u32)>> {
    let rest = text.lines().next()?.strip_prefix("ffmpeg version ")?;
    let v = rest.split_whitespace().next()?;
    if v.starts_with("N-") || v.starts_with("git") {
        return Some(None);
    }
    let v = v.trim_start_matches('n');
    let mut parts = v.split(|c: char| !c.is_ascii_digit());
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next().and_then(|m| m.parse().ok()).unwrap_or(0);
    Some(Some((major, minor)))
}

/// 解析 `ffmpeg -encoders` 输出的编码器名称。
pub fn parse_encoders(text: &str) -> HashSet<String> {
    text.lines()
        .skip_while(|l| !l.trim_start().starts_with("------"))
        .skip(1)
        .filter_map(|l| {
            let mut it = l.split_whitespace();
            let flags = it.next()?;
            (flags.len() == 6).then(|| it.next().map(str::to_owned))?
        })
        .collect()
}

fn stderr_tail(stderr: &[u8], max_lines: usize) -> String {
    let text = String::from_utf8_lossy(stderr);
    let lines: Vec<&str> = text
        .lines()
        .map(|line| line.rsplit('\r').next().unwrap_or_default().trim_end())
        .filter(|line| !line.is_empty())
        .collect();
    let start = lines.len().saturating_sub(max_lines);
    lines[start..].join("\n")
}
