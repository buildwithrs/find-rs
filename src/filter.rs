use glob::Pattern;
use regex::Regex;
use std::{fs, os::unix::fs::MetadataExt, path::Path};

use crate::Options;

#[derive(Debug, Default)]
pub struct Filter {
    pub path: Option<glob::Pattern>,
    pub name: Option<glob::Pattern>,
    pub regex: Option<Regex>,
    pub depth: Option<usize>,
    pub uid: Option<u32>,
}

impl Filter {
    pub fn from_options(opts: &Options) -> Result<Self, String> {
        let mut filter = Filter::default();
        let name = match opts.name.as_deref() {
            Some(pat) => Some(Pattern::new(pat).map_err(|_| "invalid pattern".to_owned())?),
            None => None,
        };

        let path = match &opts.path {
            Some(p) => Some(Pattern::new(&p).map_err(|e| format!("invalid path pattern:  {e}"))?),
            None => None,
        };

        let regex = match &opts.regex {
            Some(pat) => {
                let p = format!("^(?:{pat})$");
                Some(Regex::new(&p).map_err(|e| format!("invalid regex pattern: {e}"))?)
            }
            None => None,
        };

        let uid = match &opts.user {
            Some(un) => {
                let uid = uzers::get_user_by_name(&un);
                println!("{:?}", uid);
                if uid.is_none() {
                    return Err(format!("user not found"));
                }

                Some(uid.unwrap().uid())
            }
            None => None,
        };

        filter.name = name;
        filter.path = path;
        filter.regex = regex;
        filter.uid = uid;

        filter.depth = match opts.depth {
            Some(d) => Some(d),
            None => None,
        };

        Ok(filter)
    }

    pub fn matches(&self, path: &Path, depth: usize) -> Result<bool, String> {
        if let Some(d) = self.depth {
            if depth != d {
                return Ok(false);
            }
        }

        if let Some(name) = &self.name {
            let n = path
                .file_name()
                .map(|v| v.to_string_lossy())
                .unwrap_or_else(|| path.to_string_lossy());
            if !name.matches(&n) {
                return Ok(false);
            }
        }

        if let Some(pat) = &self.path {
            let p = path.to_string_lossy();
            if !pat.matches(&p) {
                return Ok(false);
            }
        }

        if let Some(re) = &self.regex {
            if !re.is_match(&path.to_string_lossy()) {
                return Ok(false);
            }
        }

        if let Some(uid) = &self.uid {
            let meta = fs::symlink_metadata(path).map_err(|e| format!("{e}"))?;
            if meta.uid() != *uid {
                return Ok(false);
            }
        }

        Ok(true)
    }
}
