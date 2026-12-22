use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

pub const MAX_FILE_BYTES: u64 = 1 << 20;
pub const MAX_FILES: usize = 512;
const MAX_TYPES_PER_FILE: usize = 256;
const MAX_ENTRIES: usize = 1024;
const MAX_KEYS: usize = 128;
pub const DEFAULT_GRID: f64 = 64.0;
pub const GAME_DIR: &str = "scripts/hammer/sprinkle";

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum SprinkleSource {
    Disk(PathBuf),
    Game { path: String, disk: Option<PathBuf> },
}

impl SprinkleSource {
    pub fn disk_path(&self) -> Option<&Path> {
        match self {
            SprinkleSource::Disk(p) => Some(p),
            SprinkleSource::Game { disk, .. } => disk.as_deref(),
        }
    }

    pub fn label(&self) -> String {
        match self {
            SprinkleSource::Disk(p) => p.display().to_string(),
            SprinkleSource::Game { path, .. } => path.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SprinkleEntry {
    pub weight: f64,
    pub keyvalues: Vec<(String, String)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SprinkleType {
    pub name: String,
    pub source: SprinkleSource,
    pub base: Vec<(String, String)>,
    pub grid: Option<[f64; 2]>,
    pub entries: Vec<SprinkleEntry>,
    classes: HashSet<String>,
    models: HashSet<String>,
    total_weight: f64,
}

fn reserved(key: &str) -> bool {
    ["grid", "origin", "id"].iter().any(|r| key.eq_ignore_ascii_case(r))
}

fn set_kv(kv: &mut Vec<(String, String)>, key: &str, value: &str) {
    match kv.iter_mut().find(|(k, _)| k.eq_ignore_ascii_case(key)) {
        Some(slot) => value.clone_into(&mut slot.1),
        None => kv.push((key.to_owned(), value.to_owned())),
    }
}

fn model_key(m: &str) -> String {
    m.trim().replace('\\', "/").to_ascii_lowercase()
}

fn parse_grid(text: &str) -> Option<[f64; 2]> {
    let nums: Vec<f64> = text.split_ascii_whitespace().take(3).filter_map(|t| t.parse().ok()).collect();
    let ok = |v: f64| v.is_finite() && (1.0..=16384.0).contains(&v);
    match nums[..] {
        [a] if ok(a) => Some([a, a]),
        [a, b, ..] if ok(a) && ok(b) => Some([a, b]),
        _ => None,
    }
}

impl SprinkleType {
    fn new(name: String, source: SprinkleSource, base: Vec<(String, String)>, grid: Option<[f64; 2]>) -> Self {
        Self {
            name,
            source,
            base,
            grid,
            entries: Vec::new(),
            classes: HashSet::new(),
            models: HashSet::new(),
            total_weight: 0.0,
        }
    }

    fn finish(mut self) -> Option<Self> {
        self.entries.retain(|e| e.weight.is_finite() && e.weight > 0.0);
        if self.entries.is_empty() {
            return None;
        }
        self.total_weight = self.entries.iter().map(|e| e.weight).sum();
        for i in 0..self.entries.len() {
            let kv = self.entity_keyvalues(i);
            let class = kv.iter().find(|(k, _)| k.eq_ignore_ascii_case("classname")).map(|(_, v)| v.trim());
            if let Some(c) = class.filter(|c| !c.is_empty()) {
                self.classes.insert(c.to_ascii_lowercase());
            }
            if let Some((_, m)) = kv.iter().find(|(k, _)| k.eq_ignore_ascii_case("model")) {
                self.models.insert(model_key(m));
            }
        }
        (!self.classes.is_empty() && self.total_weight.is_finite()).then_some(self)
    }

    pub fn entity_keyvalues(&self, index: usize) -> Vec<(String, String)> {
        let mut kv: Vec<(String, String)> = Vec::with_capacity(self.base.len() + 4);
        let entry = self.entries.get(index).map(|e| e.keyvalues.as_slice()).unwrap_or(&[]);
        for (k, v) in self.base.iter().chain(entry) {
            if !reserved(k) {
                set_kv(&mut kv, k, v);
            }
        }
        kv
    }

    pub fn pick(&self, r: f64) -> Option<usize> {
        if self.entries.is_empty() {
            return None;
        }
        let r = if r.is_finite() { r.clamp(0.0, 1.0) } else { 0.0 };
        let mut target = r * self.total_weight;
        for (i, e) in self.entries.iter().enumerate() {
            if target < e.weight {
                return Some(i);
            }
            target -= e.weight;
        }
        Some(self.entries.len() - 1)
    }

    pub fn grid_or_default(&self) -> [f64; 2] {
        self.grid.unwrap_or([DEFAULT_GRID, DEFAULT_GRID])
    }

    pub fn owns(&self, entity: &hp_vmf::Entity) -> bool {
        if !self.classes.contains(&entity.classname.trim().to_ascii_lowercase()) {
            return false;
        }
        self.models.is_empty() || entity.get("model").is_some_and(|m| self.models.contains(&model_key(m)))
    }

    pub fn model_count(&self) -> usize {
        self.models.len()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SprinkleDraft {
    pub name: String,
    pub base: Vec<(String, String)>,
    pub grid: [f64; 2],
    pub entries: Vec<SprinkleEntry>,
}

impl Default for SprinkleDraft {
    fn default() -> Self {
        Self {
            name: String::new(),
            base: vec![("classname".to_owned(), "prop_static".to_owned())],
            grid: [DEFAULT_GRID, DEFAULT_GRID],
            entries: Vec::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DraftIssue {
    Name,
    Class,
    Entries,
}

fn clean(text: &str) -> String {
    text.trim().chars().filter(|c| *c != '"' && !c.is_control()).collect()
}

fn number(v: f64) -> String {
    let r = (v * 1000.0).round() / 1000.0;
    format!("{r}")
}

impl SprinkleDraft {
    pub fn of(t: &SprinkleType) -> Self {
        Self { name: t.name.clone(), base: t.base.clone(), grid: t.grid_or_default(), entries: t.entries.clone() }
    }

    pub fn class(&self) -> &str {
        self.base.iter().find(|(k, _)| k.eq_ignore_ascii_case("classname")).map_or("", |(_, v)| v.trim())
    }

    pub fn set_class(&mut self, class: &str) {
        set_kv(&mut self.base, "classname", class.trim());
    }

    pub fn add_model(&mut self, model: &str, skin: u32) {
        let mut keyvalues = vec![("model".to_owned(), clean(model).replace('\\', "/"))];
        if skin > 0 {
            keyvalues.push(("skin".to_owned(), skin.to_string()));
        }
        if !self.entries.iter().any(|e| e.keyvalues == keyvalues) && self.entries.len() < MAX_ENTRIES {
            self.entries.push(SprinkleEntry { weight: 1.0, keyvalues });
        }
    }

    pub fn issue(&self) -> Option<DraftIssue> {
        if clean(&self.name).is_empty() {
            return Some(DraftIssue::Name);
        }
        if !self.entries.iter().any(|e| e.weight.is_finite() && e.weight > 0.0) {
            return Some(DraftIssue::Entries);
        }
        let own_class = |e: &SprinkleEntry| {
            e.keyvalues.iter().any(|(k, v)| k.eq_ignore_ascii_case("classname") && !v.trim().is_empty())
        };
        (self.class().is_empty() && !self.entries.iter().all(own_class)).then_some(DraftIssue::Class)
    }

    pub fn text(&self) -> String {
        let mut out = format!("\"{}\"\r\n{{\r\n\tbase\r\n\t{{\r\n", clean(&self.name));
        let pairs = |list: &[(String, String)], out: &mut String| {
            for (k, v) in list {
                let k = clean(k);
                if !k.is_empty() && !reserved(&k) {
                    out.push_str(&format!("\t\t\"{k}\" \"{}\"\r\n", clean(v)));
                }
            }
        };
        pairs(&self.base, &mut out);
        out.push_str(&format!("\t\t\"grid\" \"{} {}\"\r\n\t}}\r\n", number(self.grid[0]), number(self.grid[1])));
        for e in self.entries.iter().filter(|e| e.weight.is_finite() && e.weight > 0.0) {
            out.push_str(&format!("\t\"{}\"\r\n\t{{\r\n", number(e.weight)));
            pairs(&e.keyvalues, &mut out);
            out.push_str("\t}\r\n");
        }
        out.push_str("}\r\n");
        out
    }
}

pub fn is_own(t: &SprinkleType, user_dir: &Path) -> bool {
    matches!(&t.source, SprinkleSource::Disk(p) if p.starts_with(user_dir))
}

fn file_drafts(path: &Path) -> Vec<SprinkleDraft> {
    let Ok(bytes) = std::fs::read(path) else { return Vec::new() };
    let text = hp_kv::decode(&bytes).0.into_owned();
    let (types, _) = parse_checked(&text, &SprinkleSource::Disk(path.to_path_buf()));
    types.iter().map(SprinkleDraft::of).collect()
}

fn write_drafts(path: &Path, drafts: &[SprinkleDraft]) -> std::io::Result<()> {
    if path.is_file() {
        std::fs::copy(path, path.with_extension("txt.bak"))?;
    }
    if drafts.is_empty() {
        return std::fs::remove_file(path);
    }
    let text: String = drafts.iter().map(SprinkleDraft::text).collect::<Vec<_>>().join("\r\n");
    let temp = path.with_extension("txt.tmp");
    std::fs::write(&temp, text)?;
    std::fs::rename(&temp, path)
}

pub fn save_draft(draft: &SprinkleDraft, replaces: Option<&SprinkleType>, user_dir: &Path) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(user_dir)?;
    let own = replaces.filter(|t| is_own(t, user_dir));
    let path = match own.and_then(|t| t.source.disk_path()) {
        Some(p) => p.to_path_buf(),
        None => {
            let stem: String = clean(&draft.name)
                .to_lowercase()
                .chars()
                .map(|c| if c.is_alphanumeric() || c == '-' { c } else { '_' })
                .take(60)
                .collect();
            user_dir.join(format!("{stem}.txt"))
        }
    };
    let mut drafts = file_drafts(&path);
    let old = own.map(|t| t.name.clone());
    let at = drafts.iter().position(|d| old.as_deref().is_some_and(|o| d.name.eq_ignore_ascii_case(o)));
    match at {
        Some(i) => drafts[i] = draft.clone(),
        None => {
            drafts.retain(|d| !d.name.eq_ignore_ascii_case(&draft.name));
            drafts.push(draft.clone());
        }
    }
    write_drafts(&path, &drafts)?;
    Ok(path)
}

pub fn delete_type(t: &SprinkleType, user_dir: &Path) -> std::io::Result<()> {
    let Some(path) = t.source.disk_path().filter(|_| is_own(t, user_dir)) else {
        return Err(std::io::Error::other("this type does not come from the Hammer Pro folder"));
    };
    let mut drafts = file_drafts(path);
    drafts.retain(|d| !d.name.eq_ignore_ascii_case(&t.name));
    write_drafts(path, &drafts)
}

pub fn parse_file(text: &str, source: &SprinkleSource) -> (Vec<SprinkleType>, Vec<String>) {
    let (root, _) = hp_kv::parse_with_issues(text);
    let mut types = Vec::new();
    let mut warnings = Vec::new();
    for block in root.children.iter().take(MAX_TYPES_PER_FILE) {
        let name = block.name.trim();
        if name.is_empty() {
            continue;
        }
        let mut base: Vec<(String, String)> = Vec::new();
        let mut grid = block.get("grid").and_then(parse_grid);
        for b in block.children.iter().filter(|b| b.name.trim().eq_ignore_ascii_case("base")) {
            for (k, v) in b.props.iter().take(MAX_KEYS) {
                if k.eq_ignore_ascii_case("grid") {
                    grid = parse_grid(v).or(grid);
                } else if !reserved(k) {
                    set_kv(&mut base, k, v);
                }
            }
        }
        for (k, v) in block.props.iter().take(MAX_KEYS) {
            if !reserved(k) {
                set_kv(&mut base, k, v);
            }
        }
        let mut t = SprinkleType::new(name.to_owned(), source.clone(), base, grid);
        for b in block.children.iter().filter(|b| !b.name.trim().eq_ignore_ascii_case("base")).take(MAX_ENTRIES) {
            let Ok(weight) = b.name.trim().parse::<f64>() else {
                warnings.push(format!("{}: {name}: entry \"{}\" has no numeric weight", source.label(), b.name));
                continue;
            };
            let keyvalues: Vec<(String, String)> = b.props.iter().take(MAX_KEYS).cloned().collect();
            t.entries.push(SprinkleEntry { weight, keyvalues });
        }
        match t.finish() {
            Some(t) => types.push(t),
            None => warnings.push(format!("{}: {name}: no usable entry", source.label())),
        }
    }
    (types, warnings)
}

#[derive(Clone, Debug, Default)]
pub struct SprinkleLibrary {
    pub types: Vec<Arc<SprinkleType>>,
    pub warnings: Vec<String>,
    pub files: usize,
}

impl SprinkleLibrary {
    pub fn find(&self, name: &str) -> Option<&Arc<SprinkleType>> {
        let name = name.trim();
        self.types.iter().find(|t| t.name.eq_ignore_ascii_case(name))
    }
}

type CachedFile = (Option<(SystemTime, u64)>, u64, Vec<SprinkleType>, Vec<String>);

#[derive(Debug, Default)]
pub struct ScanCache {
    files: HashMap<SprinkleSource, CachedFile>,
}

#[derive(Clone, Debug, Default)]
pub struct ScanSources {
    pub fs: Option<hp_fs::GameFs>,
    pub dirs: Vec<PathBuf>,
    pub user: Option<PathBuf>,
}

pub fn default_dirs(gmod_root: Option<&Path>, user_dir: &Path) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(root) = gmod_root {
        let bin = root.join("bin");
        dirs.push(bin.join("hammerplusplus").join("scripts").join("sprinkle"));
        dirs.push(bin.join("win64").join("hammerplusplus").join("scripts").join("sprinkle"));
        dirs.push(bin.join("scripts").join("hammer").join("sprinkle"));
        dirs.push(bin.join("win64").join("scripts").join("hammer").join("sprinkle"));
    }
    dirs.push(user_dir.to_path_buf());
    dirs
}

fn stamp(path: &Path) -> Option<(SystemTime, u64)> {
    let m = std::fs::metadata(path).ok()?;
    Some((m.modified().ok()?, m.len()))
}

fn max_depth(text: &str) -> usize {
    let b = text.as_bytes();
    let (mut i, mut depth, mut max) = (0usize, 0usize, 0usize);
    while i < b.len() {
        match b[i] {
            b'"' => {
                i += 1;
                while i < b.len() && b[i] != b'"' {
                    i += 1;
                }
            }
            b'/' if b.get(i + 1) == Some(&b'/') => {
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
            }
            b'{' => {
                depth += 1;
                max = max.max(depth);
            }
            b'}' => depth = depth.saturating_sub(1),
            _ => {}
        }
        i += 1;
    }
    max
}

const MAX_DEPTH: usize = 16;

fn parse_checked(text: &str, source: &SprinkleSource) -> (Vec<SprinkleType>, Vec<String>) {
    if max_depth(text) > MAX_DEPTH {
        return (Vec::new(), vec![format!("{}: blocks nested too deeply", source.label())]);
    }
    parse_file(text, source)
}

struct Scanner<'a> {
    cache: &'a mut ScanCache,
    seen: HashSet<SprinkleSource>,
    lib: SprinkleLibrary,
}

impl Scanner<'_> {
    fn add(
        &mut self,
        source: SprinkleSource,
        stamp: Option<(SystemTime, u64)>,
        generation: u64,
        read: impl FnOnce() -> Option<String>,
    ) {
        if !self.seen.insert(source.clone()) {
            return;
        }
        let cached =
            self.cache.files.get(&source).filter(|(s, g, _, _)| stamp.is_some() && *s == stamp && *g == generation);
        let (types, warnings) = match cached {
            Some((_, _, t, w)) => (t.clone(), w.clone()),
            None => {
                let Some(text) = read() else { return };
                let (t, w) = parse_checked(&text, &source);
                self.cache.files.insert(source, (stamp, generation, t.clone(), w.clone()));
                (t, w)
            }
        };
        self.lib.files += 1;
        self.lib.types.extend(types.into_iter().map(Arc::new));
        self.lib.warnings.extend(warnings);
    }
}

pub fn scan(sources: &ScanSources, cache: &mut ScanCache) -> SprinkleLibrary {
    let mut s = Scanner { cache, seen: HashSet::new(), lib: SprinkleLibrary::default() };
    for dir in &sources.dirs {
        let Ok(read_dir) = std::fs::read_dir(dir) else { continue };
        let mut files: Vec<PathBuf> = read_dir
            .flatten()
            .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("txt")))
            .take(MAX_FILES)
            .collect();
        files.sort();
        for path in files {
            let st = stamp(&path);
            if st.is_some_and(|(_, len)| len > MAX_FILE_BYTES) {
                s.lib.warnings.push(format!("{}: file too large", path.display()));
                continue;
            }
            let p = path.clone();
            s.add(SprinkleSource::Disk(path), st, 0, move || {
                std::fs::read(&p).ok().map(|b| hp_kv::decode(&b).0.into_owned())
            });
        }
    }
    if let Some(fs) = &sources.fs {
        let generation = fs.generation();
        for entry in fs.list(GAME_DIR, Some("txt")).into_iter().take(MAX_FILES) {
            let disk = fs.disk_path(&entry.name);
            if disk.as_ref().is_some_and(|d| s.seen.contains(&SprinkleSource::Disk(d.clone()))) {
                continue;
            }
            let st = match &disk {
                Some(d) => stamp(d),
                None => Some((SystemTime::UNIX_EPOCH, 0)),
            };
            let name = entry.name.clone();
            s.add(SprinkleSource::Game { path: entry.name, disk }, st, generation, || {
                fs.read(&name).filter(|b| b.len() as u64 <= MAX_FILE_BYTES).map(|b| hp_kv::decode(&b).0.into_owned())
            });
        }
    }
    let mut lib = s.lib;
    let own = |t: &SprinkleType| matches!(&t.source, SprinkleSource::Disk(p) if sources.user.as_deref().is_some_and(|u| p.starts_with(u)));
    lib.types.sort_by_key(|t| (t.name.to_ascii_lowercase(), !own(t)));
    lib.types.dedup_by(|b, a| a.name.eq_ignore_ascii_case(&b.name));
    lib
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r#""Example: Jungle Foliage" //This is what shows up in Type
{
	base //The base values
	{
		"classname" "prop_static"
		grid "64 64" // The default grid size
	}
	10 //chance
	{
		"model" "models/props_island/island_plant01.mdl"
		"ignorenormals" "1"
	}
	30
	{
		"model" "models/props_island/island_plant02.mdl"
		"skin" "1"
	}
	junk { "model" "x.mdl" }
	0 { "model" "never.mdl" }
}
"Rocks" { base { "classname" "prop_static" } 1 { "model" "models/rock.mdl" "classname" "prop_physics" } }
"Empty" { base { "classname" "info_target" } }
"#;

    fn src() -> SprinkleSource {
        SprinkleSource::Disk(PathBuf::from("example.txt"))
    }

    #[test]
    fn parses_hammer_definitions() {
        let (types, warnings) = parse_file(EXAMPLE, &src());
        assert_eq!(types.len(), 2, "{warnings:?}");
        assert_eq!(warnings.len(), 2, "{warnings:?}");
        let t = &types[0];
        assert_eq!(t.name, "Example: Jungle Foliage");
        assert_eq!(t.grid, Some([64.0, 64.0]));
        assert_eq!(t.entries.len(), 2, "zero weights are dropped");
        let kv = t.entity_keyvalues(1);
        assert_eq!(
            kv,
            vec![
                ("classname".to_owned(), "prop_static".to_owned()),
                ("model".to_owned(), "models/props_island/island_plant02.mdl".to_owned()),
                ("skin".to_owned(), "1".to_owned()),
            ]
        );
        assert_eq!(t.pick(0.0), Some(0));
        assert_eq!(t.pick(0.249), Some(0));
        assert_eq!(t.pick(0.26), Some(1));
        assert_eq!(t.pick(1.0), Some(1));
        assert_eq!(t.pick(f64::NAN), Some(0));
        assert_eq!(t.model_count(), 2);
        let rocks = &types[1];
        assert_eq!(rocks.grid_or_default(), [DEFAULT_GRID, DEFAULT_GRID]);
        let mut e = hp_vmf::Entity { classname: "prop_physics".to_owned(), ..Default::default() };
        e.set("model", "Models\\Rock.mdl");
        assert!(rocks.owns(&e));
        e.set("model", "models/other.mdl");
        assert!(!rocks.owns(&e));
        e.classname = "prop_static".to_owned();
        assert!(!rocks.owns(&e), "only the classes of the entries count");
    }

    #[test]
    fn junk_never_panics() {
        for text in [
            "",
            "{",
            "}}}}",
            "\"a\" { 1 { \"classname\" } }",
            "\"a\" { -5 { \"classname\" \"x\" } }",
            "a { 1e400 { classname x } }",
        ] {
            let (types, _) = parse_file(text, &src());
            assert!(types.iter().all(|t| t.total_weight.is_finite()));
        }
        assert_eq!(parse_grid("0 0"), None);
        assert_eq!(parse_grid("32"), Some([32.0, 32.0]));
        assert_eq!(parse_grid("nan 3"), None);
        let deep = "a {".repeat(100_000);
        let (types, warnings) = parse_checked(&deep, &src());
        assert!(types.is_empty() && warnings.len() == 1);
        assert_eq!(max_depth("a { \"{\" b { } // {{{{\n }"), 2);
    }

    #[test]
    fn scans_folders_with_a_cache() {
        let dir = std::env::temp_dir().join(format!("hp_sprinkle_scan_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("dir");
        std::fs::write(dir.join("a.txt"), EXAMPLE).expect("write");
        std::fs::write(dir.join("b.TXT"), "\"Zeta\" { 1 { \"classname\" \"info_target\" } }").expect("write");
        std::fs::write(dir.join("c.cfg"), "\"Ignored\" { 1 { \"classname\" \"x\" } }").expect("write");
        let sources = ScanSources { fs: None, dirs: vec![dir.clone(), dir.join("missing")], user: None };
        let mut cache = ScanCache::default();
        let lib = scan(&sources, &mut cache);
        let names: Vec<&str> = lib.types.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(names, ["Example: Jungle Foliage", "Rocks", "Zeta"]);
        assert_eq!(lib.files, 2);
        assert!(lib.find("rocks").is_some());
        let again = scan(&sources, &mut cache);
        assert_eq!(again.types.len(), 3);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn drafts_round_trip_and_own_files_win() {
        let dir = std::env::temp_dir().join(format!("hp_sprinkle_{}", std::process::id()));
        let (own, other) = (dir.join("own"), dir.join("other"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&other).unwrap();
        std::fs::write(other.join("rocks.txt"), EXAMPLE).unwrap();
        let sources = ScanSources { fs: None, dirs: vec![other.clone(), own.clone()], user: Some(own.clone()) };
        let lib = scan(&sources, &mut ScanCache::default());
        let rocks = lib.find("Rocks").expect("rocks").clone();
        let mut draft = SprinkleDraft::of(&rocks);
        draft.grid = [96.0, 48.0];
        draft.add_model("models\\new\"rock.mdl", 2);
        assert_eq!(draft.issue(), None);
        let path = save_draft(&draft, Some(&rocks), &own).expect("saved");
        assert!(path.starts_with(&own), "a type of another folder is copied, its file is never touched");
        let lib = scan(&sources, &mut ScanCache::default());
        assert_eq!(lib.types.iter().filter(|t| t.name == "Rocks").count(), 1);
        let mine = lib.find("Rocks").expect("rocks").clone();
        assert!(is_own(&mine, &own));
        assert_eq!(mine.grid, Some([96.0, 48.0]));
        assert_eq!(
            mine.entity_keyvalues(1)[1..],
            [("model".to_owned(), "models/newrock.mdl".to_owned()), ("skin".to_owned(), "2".to_owned())]
        );
        let mut renamed = SprinkleDraft::of(&mine);
        renamed.name = "Big rocks".to_owned();
        assert_eq!(save_draft(&renamed, Some(&mine), &own).expect("renamed"), path);
        let lib = scan(&sources, &mut ScanCache::default());
        let big = lib.find("Big rocks").expect("renamed").clone();
        delete_type(&big, &own).expect("deleted");
        assert!(!path.exists() && path.with_extension("txt.bak").is_file());
        assert!(delete_type(&rocks, &own).is_err());
        assert_eq!(SprinkleDraft::default().issue(), Some(DraftIssue::Name));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
