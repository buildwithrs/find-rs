use std::fs;
use std::path::{Path, PathBuf};

use crate::{Filter, Options};

/// walk the dir in Depth First
pub fn walk_dir(root: &Path, opts: &Options, filter: &Filter) -> Result<(), String> {
    let meta = fs::symlink_metadata(root).map_err(|e| format!("{e}"))?;
    if !meta.is_dir() {
        return Ok(());
    }

    let mut stack: Vec<(PathBuf, usize)> = vec![(root.to_path_buf(), 0)];
    while let Some((fp, depth)) = stack.pop() {
        if depth >= opts.mindepth {
            if filter.matches(&fp, depth)? {
                println!("{}", fp.display());
            }
        }

        if opts.maxdepth.is_some_and(|d| depth >= d) {
            continue;
        }

        let mut children = Vec::new();
        let meta1 = fs::symlink_metadata(&fp).map_err(|e| format!("read meta: {e}"))?;
        if !meta1.is_dir() {
            continue;
        }

        let entries = fs::read_dir(&fp).map_err(|e| format!("read dir failed: {e}"))?;
        for entry in entries {
            let ent = entry.map_err(|e| format!("entry err: {e}"))?;
            children.push((ent.path(), depth + 1));
        }

        children.sort();
        while let Some(ent) = children.pop() {
            stack.push(ent);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::{fs, path::Path};

    #[test]
    fn test_walk() {
        let p = Path::new(".");
        let meta = fs::symlink_metadata(&p);
        assert!(meta.is_ok());
        assert!(meta.unwrap().is_dir());
    }
}
