//! Persistent learning state. Lesson keys remain stable when the syllabus changes.
use crate::{
    course::{COUNT, STAGES, TOPICS, span},
    labs::LABS,
};
use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

fn is_default<T: Default + PartialEq>(value: &T) -> bool {
    *value == T::default()
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
#[derive(Default, Serialize, Deserialize, Clone, PartialEq)]
#[serde(default)]
pub struct Card {
    #[serde(skip_serializing_if = "is_default")]
    pub due: u64,
    #[serde(skip_serializing_if = "is_default")]
    pub level: usize,
    #[serde(skip_serializing_if = "is_default")]
    pub errors: u32,
    #[serde(skip_serializing_if = "is_default")]
    pub tries: u32,
    #[serde(skip_serializing_if = "is_default")]
    pub passed: bool,
}
impl Card {
    pub fn answer(&mut self, success: bool, t: u64) {
        self.tries = self.tries.saturating_add(1);
        if success {
            self.passed = true;
            if self.due <= t {
                let days = [1, 3, 7, 14, 30, 60];
                self.due = t.saturating_add(days[self.level.min(days.len() - 1)] * 86400);
                self.level = self.level.saturating_add(1).min(days.len() - 1);
            }
        } else {
            self.errors = self.errors.saturating_add(1);
            self.level = 0;
            self.due = t;
        }
    }
}
#[derive(Default, Serialize, Deserialize, Clone, PartialEq)]
#[serde(default)]
pub struct Record {
    #[serde(skip_serializing_if = "is_default")]
    pub evidence: u8,
    #[serde(skip_serializing_if = "is_default")]
    pub predicted: bool,
    #[serde(skip_serializing_if = "is_default")]
    pub computed: bool,
    #[serde(skip_serializing_if = "is_default")]
    pub diagnosed: bool,
    #[serde(skip_serializing_if = "is_default")]
    pub cards: [Card; 2],
    #[serde(skip_serializing_if = "is_default")]
    pub checked: [bool; 3],
    #[serde(skip_serializing_if = "is_default")]
    pub started: bool,
    #[serde(skip_serializing_if = "is_default")]
    pub tab: usize,
    #[serde(skip_serializing_if = "is_default")]
    pub star: bool,
}
impl Record {
    pub fn done(&self) -> bool {
        self.classroom() && self.computed && self.diagnosed
    }
    pub fn classroom(&self) -> bool {
        self.cards.iter().all(|c| c.passed) && self.checked.iter().all(|x| *x)
    }
}
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Progress {
    #[serde(skip)]
    read_only: bool,
    #[serde(skip_serializing_if = "is_default")]
    schema: u32,
    pub challenges: Vec<bool>,
    pub indicator: [usize; 8],
    pub records: Vec<Record>,
    pub ids: Vec<String>,
    pub checks: Vec<[bool; 3]>,
    pub station: [usize; STAGES.len()],
    pub work: [u16; STAGES.len()],
    pub routes: [Vec<crate::layout::Edge>; 2],
    pub solved: [u8; STAGES.len()],
    pub current: usize,
    pub theme: usize,
    pub text: usize,
    pub no_grid: bool,
}
impl Progress {
    /// Hold the lock file for the window lifetime. Locking progress.json itself
    /// would lose exclusion on the first atomic replacement of the file.
    pub fn open(path: &Path) -> (Self, String, Option<fs::File>) {
        let lock = (|| -> io::Result<_> {
            fs::create_dir_all(path)?;
            let f = fs::OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(false)
                .open(path.join(".writer.lock"))?;
            f.try_lock()?;
            Ok(f)
        })();
        match lock {
            Ok(file) => {
                let (profile, warning) = Self::load(path);
                (profile, warning, Some(file))
            }
            Err(e) => {
                let mut profile = Self::read(path).unwrap_or_default();
                profile.read_only = true;
                profile.normalize();
                (
                    profile,
                    format!("无法独占学习档案，本窗口不保存进度 · {e}"),
                    None,
                )
            }
        }
    }

    fn read(path: &Path) -> io::Result<Self> {
        use std::io::Read;
        const LIMIT: u64 = 4 * 1024 * 1024;
        let file = match fs::File::open(path.join("progress.json")) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            result => result?,
        };
        let mut bytes = Vec::with_capacity(file.metadata()?.len().min(LIMIT) as usize);
        file.take(LIMIT + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > LIMIT {
            return Err(io::Error::other("进度超过 4 MiB"));
        }
        match serde_json::from_slice(&bytes) {
            Ok(value) => Ok(value),
            Err(e) => {
                // New schemas can change a field's *type*. A failure to
                // decode that field must never move the newer profile aside.
                #[derive(Deserialize)]
                struct Header {
                    schema: u64,
                }
                if let Ok(header) = serde_json::from_slice::<Header>(&bytes)
                    && header.schema > 1
                {
                    return Err(io::Error::other("此档案来自较新版本"));
                }
                Err(io::Error::new(io::ErrorKind::InvalidData, e))
            }
        }
    }

    pub fn load(path: &Path) -> (Self, String) {
        let (mut value, warning) = match Self::read(path) {
            Ok(value) if value.schema > 1 => (
                Self {
                    read_only: true,
                    ..value
                },
                "此档案来自较新版本，本窗口不保存进度".into(),
            ),
            Ok(value) => (value, String::new()),
            Err(e) if e.kind() == io::ErrorKind::InvalidData => {
                // Keep the only copy intact unless the original can be preserved.
                let backup = tempfile::Builder::new()
                    .prefix("progress-")
                    .suffix(".bak")
                    .tempfile_in(path)
                    .and_then(|f| {
                        let (_, p) = f.keep().map_err(|e| e.error)?;
                        fs::rename(path.join("progress.json"), &p)?;
                        Ok(p)
                    });
                match backup {
                    Ok(p) => (
                        Self::default(),
                        format!(
                            "进度损坏，原件已保存为 {}",
                            p.file_name().unwrap().to_string_lossy()
                        ),
                    ),
                    Err(_) => (
                        Self {
                            read_only: true,
                            ..Self::default()
                        },
                        "进度损坏且无法备份，已暂停写入".into(),
                    ),
                }
            }
            Err(e) => (
                Self {
                    read_only: true,
                    ..Self::default()
                },
                format!("无法读取进度，已暂停写入 · {e}"),
            ),
        };
        value.normalize();
        (value, warning)
    }

    fn normalize(&mut self) {
        self.schema = 1;
        if self
            .ids
            .iter()
            .map(String::as_str)
            .eq(TOPICS.iter().map(|t| t.key))
        {
            self.records.resize_with(COUNT, Record::default);
        } else if self.records.is_empty() && self.ids.is_empty() {
            self.records.resize_with(COUNT, Record::default);
            self.ids = TOPICS.iter().map(|t| t.key.to_owned()).collect();
        } else {
            self.remap();
        }
        for r in &mut self.records {
            r.tab = r.tab.min(4);
            r.evidence = r.evidence.min(3);
        }
        for n in &mut self.indicator {
            if *n > 3 {
                *n = 0;
            }
        }
        self.challenges.resize(LABS.len(), false);
        self.checks.resize(STAGES.len(), [false; 3]);
        for route in &mut self.routes {
            let mut seen = [false; 64];
            route
                .retain(|&(a, b)| a < b && b < 8 && !std::mem::replace(&mut seen[a * 8 + b], true));
        }
        self.current = self.current.min(COUNT - 1);
        self.theme = self.theme.min(3);
        self.text = self.text.min(2);
        for solved in &mut self.solved {
            *solved &= 7;
        }
    }

    fn remap(&mut self) {
        // Pre-0.3 files stored the original six lessons per track by position.
        if self.ids.is_empty() {
            self.ids = (0..54)
                .map(|i| format!("{:02}.{:02}", i / 6 + 1, i % 6 + 1))
                .collect();
        }
        let old_key = self.ids.get(self.current);
        self.current = TOPICS
            .iter()
            .position(|r| Some(r.key) == old_key.map(String::as_str))
            .unwrap_or(0);
        let mut old: std::collections::HashMap<_, _> = std::mem::take(&mut self.ids)
            .into_iter()
            .zip(std::mem::take(&mut self.records))
            .collect();
        self.records = TOPICS
            .iter()
            .map(|r| old.remove(r.key).unwrap_or_default())
            .collect();
        self.ids = TOPICS.iter().map(|t| t.key.to_owned()).collect();
    }
    pub fn save(&self, path: &Path) -> io::Result<()> {
        if self.read_only {
            return Err(io::Error::new(io::ErrorKind::PermissionDenied, "只读模式"));
        }
        use std::io::Write;
        // The writer normally owns an existing directory. Skip the extra
        // directory lookup on each save, while supporting a missing directory.
        let mut tmp = match tempfile::NamedTempFile::new_in(path) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                fs::create_dir_all(path)?;
                tempfile::NamedTempFile::new_in(path)?
            }
            other => other?,
        };
        let mut bytes = Vec::with_capacity(16 * 1024);
        serde_json::to_writer(&mut bytes, self)?;
        tmp.write_all(&bytes)?;
        tmp.persist(path.join("progress.json"))
            .map_err(|e| e.error)?;
        Ok(())
    }
    pub fn done(&self) -> usize {
        self.records.iter().filter(|r| r.done()).count()
    }
    pub fn stage(&self, n: usize) -> usize {
        self.records[span(n)].iter().filter(|r| r.done()).count()
    }
    pub fn next(&self) -> usize {
        (self.current..COUNT)
            .chain(0..self.current)
            .find(|i| !self.records[*i].done())
            .unwrap_or(self.current)
    }
    fn practiced(&self) -> impl Iterator<Item = (usize, &Card)> {
        self.records
            .iter()
            .flat_map(|r| &r.cards)
            .enumerate()
            .filter(|(_, c)| c.tries != 0)
    }
    pub fn due_count(&self, t: u64) -> usize {
        // Count the pair directly. No card IDs or sorted rows are needed
        // for the sidebar, including on a newly created profile.
        let due = |c: &Card| usize::from(c.tries != 0 && c.due <= t);
        self.records
            .iter()
            .map(|r| due(&r.cards[0]) + due(&r.cards[1]))
            .sum()
    }
    /// A single pass, with question ID as a deterministic tie-break.
    pub fn next_due(&self, t: u64, except: usize) -> Option<usize> {
        let mut next = None;
        let mut earliest = t;
        for (id, card) in self.practiced() {
            if id != except && card.due <= t && (next.is_none() || card.due < earliest) {
                earliest = card.due;
                next = Some(id);
            }
        }
        next
    }
    /// Materialize ordered rows only on entry to the review page.
    pub fn review_ids(&self) -> Vec<usize> {
        let mut ids: Vec<_> = self.practiced().map(|(id, _)| id).collect();
        ids.sort_unstable_by_key(|&id| (self.records[id / 2].cards[id % 2].due, id));
        ids
    }
}
