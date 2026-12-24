//! Ref updates, symbolic refs, reflogs.

mod lock;

use crate::object::Oid;
use crate::repo::{Head, Repo};
use crate::util::{GitError, Result};
use lock::RefLock;
use std::io::ErrorKind;
use std::path::PathBuf;

/// Where a loose ref file lives (shared refs go to common_dir; per-worktree
/// refs like HEAD/bisect stay in git_dir).
fn ref_path(repo: &Repo, name: &str) -> PathBuf {
    if name == "HEAD"
        || name.starts_with("refs/bisect/")
        || name.starts_with("refs/worktree/")
        || name.starts_with("refs/rewritten/")
        || name == "MERGE_HEAD"
        || name == "FETCH_HEAD"
        || name == "ORIG_HEAD"
        || name == "CHERRY_PICK_HEAD"
        || name == "REBASE_HEAD"
        || name == "AUTO_MERGE"
    {
        repo.git_dir.join(name)
    } else {
        repo.common_dir.join(name)
    }
}

#[allow(dead_code)]
pub fn ref_exists(repo: &Repo, name: &str) -> bool {
    matches!(repo.resolve_ref(name), Ok(Some(_)))
}

/// Update a ref to `new`, writing a reflog entry. If `old` is Some,
/// verify the current value first (compare-and-swap).
pub fn update_ref(
    repo: &Repo,
    name: &str,
    new: &Oid,
    old_check: Option<Oid>,
    reflog_msg: &str,
) -> Result<()> {
    if name == "HEAD" {
        return update_head_checked(repo, new, old_check, reflog_msg);
    }
    let path = ref_path(repo, name);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let lock = RefLock::acquire(&path)?;
    let cur = repo.resolve_ref(name)?;
    check_old_value(name, cur, old_check)?;
    // A loose ref shadows any existing packed value.
    lock.commit(&path, format!("{}\n", new.hex()).as_bytes())?;
    append_reflog(repo, name, cur.as_ref(), new, reflog_msg)?;
    // HEAD reflog too if HEAD is symbolic pointing at this ref
    if let Ok(Head::Symbolic(h)) = repo.read_head() {
        if h == name {
            append_reflog(repo, "HEAD", cur.as_ref(), new, reflog_msg)?;
        }
    }
    Ok(())
}

fn check_old_value(name: &str, cur: Option<Oid>, old_check: Option<Oid>) -> Result<()> {
    if let Some(expected) = old_check {
        if cur != Some(expected) {
            return Err(GitError::InvalidInput(format!(
                "cannot lock ref '{}': is at {} but expected {}",
                name,
                cur.map(|o| o.hex()).unwrap_or_else(|| "<missing>".into()),
                expected
            )));
        }
    }
    Ok(())
}

/// Write a detached HEAD oid (also appends to logs/HEAD).
pub fn update_head(repo: &Repo, new: &Oid, reflog_msg: &str) -> Result<()> {
    update_head_checked(repo, new, None, reflog_msg)
}

fn update_head_checked(
    repo: &Repo,
    new: &Oid,
    old_check: Option<Oid>,
    reflog_msg: &str,
) -> Result<()> {
    let path = repo.head_path();
    let lock = RefLock::acquire(&path)?;
    let cur = repo.head_oid()?;
    check_old_value("HEAD", cur, old_check)?;
    lock.commit(&path, format!("{}\n", new.hex()).as_bytes())?;
    append_reflog(repo, "HEAD", cur.as_ref(), new, reflog_msg)?;
    Ok(())
}

/// Point HEAD at a symbolic ref (checkout branch).
pub fn set_head_symbolic(repo: &Repo, refname: &str, reflog_msg: &str) -> Result<()> {
    let path = repo.head_path();
    let lock = RefLock::acquire(&path)?;
    let cur = repo.head_oid()?;
    let new = repo.resolve_ref(refname)?.unwrap_or(Oid::ZERO);
    lock.commit(&path, format!("ref: {}\n", refname).as_bytes())?;
    append_reflog(repo, "HEAD", cur.as_ref(), &new, reflog_msg)?;
    Ok(())
}

pub fn symbolic_ref_path(repo: &Repo, name: &str) -> PathBuf {
    let legacy = repo.git_dir.join(name);
    if legacy.is_file() {
        return legacy;
    }
    ref_path(repo, name)
}

pub fn write_symbolic_ref(repo: &Repo, name: &str, target: &str) -> Result<()> {
    let path = symbolic_ref_path(repo, name);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let lock = RefLock::acquire(&path)?;
    lock.commit(&path, format!("ref: {}\n", target).as_bytes())?;
    Ok(())
}

pub fn delete_symbolic_ref(repo: &Repo, name: &str) -> Result<()> {
    let path = symbolic_ref_path(repo, name);
    let _lock = match RefLock::acquire(&path) {
        Ok(lock) => lock,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(()),
        Err(err) => return Err(err.into()),
    };
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(()),
        Err(err) => Err(err.into()),
    }
}

pub fn append_reflog(
    repo: &Repo,
    name: &str,
    old: Option<&Oid>,
    new: &Oid,
    msg: &str,
) -> Result<()> {
    // honor core.logAllRefUpdates (default true in non-bare)
    let logall = repo
        .config_get("core.logallrefupdates")
        .map(|v| crate::config::parse_bool(&v))
        .unwrap_or(repo.work_dir.is_some());
    let should_log = logall
        || name == "HEAD"
        || name.starts_with("refs/heads/")
        || name.starts_with("refs/remotes/")
        || name.starts_with("refs/notes/");
    if !should_log {
        return Ok(());
    }
    let base = if name == "HEAD"
        || name.starts_with("refs/bisect/")
        || name.starts_with("refs/worktree/")
    {
        repo.git_dir.clone()
    } else {
        repo.common_dir.clone()
    };
    let log_path = base.join("logs").join(name);
    if let Some(p) = log_path.parent() {
        std::fs::create_dir_all(p)?;
    }
    let ident = repo
        .committer_ident()
        .unwrap_or_else(|_| crate::object::Ident {
            name: "unknown".into(),
            email: "unknown".into(),
            time: 0,
            tz: "+0000".into(),
        });
    let old = old.copied().unwrap_or(Oid::ZERO);
    use std::io::Write;
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_path)?;
    let msg = msg.replace('\n', " ");
    if msg.is_empty() {
        writeln!(
            f,
            "{} {} {} {} {}",
            old.hex(),
            new.hex(),
            ident.who(),
            ident.time,
            ident.tz
        )?;
    } else {
        writeln!(
            f,
            "{} {} {} {} {}\t{}",
            old.hex(),
            new.hex(),
            ident.who(),
            ident.time,
            ident.tz,
            msg
        )?;
    }
    Ok(())
}

/// Delete a ref (loose + packed).
pub fn delete_ref(repo: &Repo, name: &str) -> Result<()> {
    let path = ref_path(repo, name);
    let mut paths = vec![path];
    let legacy_path = repo.git_dir.join(name);
    if paths[0] != legacy_path && legacy_path.is_file() {
        paths.push(legacy_path);
    }
    let mut locked_paths = Vec::new();
    for path in paths {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let lock = RefLock::acquire(&path)?;
        locked_paths.push((path, lock));
    }
    // Remove the packed value before removing its loose shadow.
    let packed = repo.common_dir.join("packed-refs");
    let packed_lock = RefLock::acquire(&packed)?;
    let packed_text = match std::fs::read_to_string(&packed) {
        Ok(text) => Some(text),
        Err(err) if err.kind() == ErrorKind::NotFound => None,
        Err(err) => return Err(err.into()),
    };
    if let Some(text) = packed_text {
        let mut out = String::new();
        let mut removed = false;
        let mut skip_peel = false;
        for line in text.lines() {
            if skip_peel && line.starts_with('^') {
                skip_peel = false;
                continue;
            }
            skip_peel = false;
            if let Some((_, rname)) = line.split_once(' ') {
                if rname.trim() == name {
                    removed = true;
                    skip_peel = true;
                    continue;
                }
            }
            out.push_str(line);
            out.push('\n');
        }
        if removed {
            packed_lock.commit(&packed, out.as_bytes())?;
        }
    }
    for (path, _) in &locked_paths {
        match std::fs::remove_file(path) {
            Ok(()) => {}
            Err(err) if err.kind() == ErrorKind::NotFound => {}
            Err(err) => return Err(err.into()),
        }
    }
    // remove reflog
    for base in [&repo.git_dir, &repo.common_dir] {
        let lp = base.join("logs").join(name);
        if lp.exists() {
            let _ = std::fs::remove_file(&lp);
        }
    }
    Ok(())
}

/// Read a reflog: newest entries first? git stores oldest→newest; we
/// return file order (oldest first).
pub fn read_reflog(repo: &Repo, name: &str) -> Vec<ReflogEntry> {
    for base in [&repo.git_dir, &repo.common_dir] {
        let p = base.join("logs").join(name);
        if let Ok(text) = std::fs::read_to_string(&p) {
            return text
                .lines()
                .filter_map(parse_reflog_line)
                .collect();
        }
    }
    Vec::new()
}

pub struct ReflogEntry {
    pub old: Oid,
    pub new: Oid,
    #[allow(dead_code)]
    pub who: String,
    #[allow(dead_code)]
    pub time: i64,
    #[allow(dead_code)]
    pub tz: String,
    pub msg: String,
}

fn parse_reflog_line(line: &str) -> Option<ReflogEntry> {
    let (main, msg) = match line.split_once('\t') {
        Some((m, g)) => (m, g.to_string()),
        None => (line, String::new()),
    };
    let mut it = main.split_whitespace();
    let old = Oid::from_hex(it.next()?).ok()?;
    let new = Oid::from_hex(it.next()?).ok()?;
    // rest: "Name <email> ts tz"
    let rest: String = it.collect::<Vec<_>>().join(" ");
    let (who, time, tz) = match rest.rfind('>') {
        Some(gt) => {
            let who = rest[..gt + 1].trim().to_string();
            let mut tt = rest[gt + 1..].split_whitespace();
            let time = tt.next().and_then(|s| s.parse().ok()).unwrap_or(0);
            let tz = tt.next().unwrap_or("+0000").to_string();
            (who, time, tz)
        }
        None => (rest, 0, "+0000".to_string()),
    };
    Some(ReflogEntry { old, new, who, time, tz, msg })
}

/// Write packed-refs from the current loose+packed ref set, then remove
/// loose copies (git pack-refs --all).
pub fn pack_refs(repo: &Repo) -> Result<()> {
    let packed = repo.common_dir.join("packed-refs");
    let lock = RefLock::acquire(&packed)?;
    let refs = repo.list_refs("refs/")?;
    let mut out = String::from("# pack-refs with: peeled fully-peeled sorted \n");
    for (name, oid) in &refs {
        out.push_str(&format!("{} {}\n", oid.hex(), name));
        // peel annotated tags
        if name.starts_with("refs/tags/") {
            if let Ok(obj) = repo.odb.read(oid) {
                if obj.0 == crate::object::ObjType::Tag {
                    if let Ok(peeled) = peel_to_non_tag(repo, oid) {
                        out.push_str(&format!("^{}\n", peeled.hex()));
                    }
                }
            }
        }
    }
    lock.commit(&packed, out.as_bytes())?;
    // A second pack may have replaced the snapshot before we could prune.
    let Ok(_packed_lock) = RefLock::acquire(&packed) else {
        return Ok(());
    };
    if std::fs::read_to_string(&packed)? != out {
        return Ok(());
    }
    // Writers may have replaced a loose ref since the packed snapshot.
    for (name, oid) in &refs {
        let path = ref_path(repo, name);
        if !path.is_file() {
            continue;
        }
        let Ok(_lock) = RefLock::acquire(&path) else {
            continue;
        };
        if let Ok(text) = std::fs::read_to_string(&path) {
            if Oid::from_hex(text.trim()).ok().as_ref() == Some(oid) {
                let _ = std::fs::remove_file(&path);
            }
        }
    }
    Ok(())
}

/// Follow tag objects to the underlying non-tag object.
pub fn peel_to_non_tag(repo: &Repo, oid: &Oid) -> Result<Oid> {
    let mut cur = *oid;
    for _ in 0..10 {
        let obj = repo.odb.read(&cur)?;
        if obj.0 == crate::object::ObjType::Tag {
            let tag = crate::object::Tag::parse(&obj.1)?;
            cur = tag.object;
        } else {
            return Ok(cur);
        }
    }
    Err(GitError::Parse("tag chain too deep".into()))
}
