//! Files shared with TextEdit, Finder and the teaching kits.
use crate::{course::*, labs::Simulator, progress::now};
#[cfg(not(feature = "walkthrough"))]
use std::path::PathBuf;
use std::{
    fs,
    io::{self, Write},
    path::Path,
    process::Command,
};
#[cfg(not(feature = "walkthrough"))]
pub fn home() -> PathBuf {
    std::env::var_os("LHARD_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("HOME").expect("Mac home directory"))
                .join("Library/Application Support/LHard")
        })
}

/// Create templates lazily and publish complete files without overwriting a learner's edits.
pub fn create_with<T: AsRef<str>>(path: &Path, render: impl FnOnce() -> T) -> io::Result<()> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_file() => return Ok(()),
        Ok(_) => {
            return Err(io::Error::other(format!(
                "文件名被其他项目占用 · {}",
                path.display()
            )));
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    let mut temp = tempfile::NamedTempFile::new_in(path.parent().unwrap_or(Path::new(".")))?;
    temp.write_all(render().as_ref().as_bytes())?;
    temp.persist_noclobber(path).map_err(|e| e.error)?;
    Ok(())
}

pub fn create(path: &Path, body: &str) -> io::Result<()> {
    create_with(path, || body)
}

impl Course {
    fn note_name(&self, i: usize) -> String {
        format!("{} {}.txt", TOPICS[i].key, self.lessons[i].title)
    }

    /// One directory snapshot per activation, independent of render frequency.
    pub fn notes(&self, path: &Path) -> io::Result<[bool; COUNT]> {
        let files = fs::read_dir(path)?
            .filter_map(Result::ok)
            .map(|f| f.file_name())
            .collect::<std::collections::HashSet<_>>();
        Ok(std::array::from_fn(|i| {
            files.contains(std::ffi::OsStr::new(&self.note_name(i)))
        }))
    }

    pub fn log_sweep(
        &self,
        base: &Path,
        i: usize,
        (x, y): (usize, usize),
        prediction: usize,
    ) -> io::Result<()> {
        let e = TOPICS[i]
            .experiment
            .as_ref()
            .ok_or_else(|| io::Error::other("本课没有参数实验"))?;
        append(
            base,
            "参数实验.csv",
            "时间戳,课号,标题,x量,x基准,x选择,y量,y选择,预测,结果量,基准,结果,单位",
            format_args!(
                "{},{},{},{},{},{},{},{},{},{},{},{},{}",
                now(),
                code(i),
                self.lessons[i].title,
                e.a,
                e.x[0],
                e.x[x],
                e.b,
                e.y[y],
                ["下降", "持平", "上升"][prediction],
                e.result,
                e.result_at(0, y),
                e.result_at(x, y),
                e.unit
            ),
        )
    }
}

fn append(base: &Path, name: &str, header: &str, row: std::fmt::Arguments<'_>) -> io::Result<()> {
    fs::create_dir_all(base)?;
    let mut file = fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(base.join(name))?;
    file.try_lock()?;
    let mut record = Vec::with_capacity(256);
    if file.metadata()?.len() == 0 {
        writeln!(record, "{header}")?;
    }
    writeln!(record, "{row}")?;
    file.write_all(&record)
}

/// All Finder/TextEdit operations run on a background executor. Waiting for the
/// short-lived macOS launcher reaps its process and lets us surface launch failures.
pub enum Open {
    Note(usize),
    Kit(usize),
    Folder,
    Board(usize, Vec<crate::layout::Edge>),
}

impl Open {
    pub fn run(self, book: &Course, base: &Path) -> io::Result<()> {
        fs::create_dir_all(base)?;
        let mut launch = Command::new("/usr/bin/open");
        let path = match self {
            Self::Folder => base.to_owned(),
            Self::Kit(i) => book.kit(i, base)?,
            Self::Note(i) => {
                let path = base.join(book.note_name(i));
                create_with(&path, || book.note(i))?;
                launch.args(["-a", "TextEdit"]);
                path
            }
            Self::Board(i, routes) => {
                let board = crate::layout::pcb(i, &routes).map_err(io::Error::other)?;
                let kit = book.kit(6, base)?;
                let mut file = tempfile::Builder::new()
                    .prefix(&format!("练习板-{}-", i + 1))
                    .suffix(".kicad_pcb")
                    .tempfile_in(kit)?;
                file.write_all(board.as_bytes())?;
                launch.arg("-R");
                file.keep().map_err(|e| e.error)?.1
            }
        };
        let status = launch.arg(path).status()?;
        if !status.success() {
            return Err(io::Error::other(format!("macOS 无法打开文件 · {status}")));
        }
        Ok(())
    }
}
impl Simulator {
    pub fn log(&self, path: &Path) -> io::Result<()> {
        let params = self
            .lab()
            .knobs
            .iter()
            .enumerate()
            .map(|(i, k)| format!("{}={}", k.name, self.label(i)))
            .collect::<Vec<_>>()
            .join(" / ");
        let readings = self
            .readings()
            .map(|(name, value)| format!("{name}={value}"))
            .join(" / ");
        let state = if self.lab().key == "cpu" {
            format!(" / step={}", self.positions()[1])
        } else {
            String::new()
        };
        append(
            path,
            "仿真读数.csv",
            "Unix秒,实验,条件,读数,挑战通过",
            format_args!(
                "{},{},{}{}, {},{}",
                now(),
                self.lab().title,
                params,
                state,
                readings,
                self.challenge().1
            ),
        )
    }
}
