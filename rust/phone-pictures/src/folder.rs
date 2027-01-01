//! The finished pictures: which files are there, and which may go.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use phone_merge::Millis;

use crate::events::Fingerprint;
use crate::limits::{FILE_LIFE, FILES};
use crate::names::{Picture, Shape};
use crate::sizes::Sizes;

#[derive(Debug)]
struct File {
    shape: Shape,
    /// When it was written or needed last, by the time of day, because a file's age outlives the app.
    used: Millis,
}

/// The folder as it is, as far as anybody has told.
#[derive(Debug, Default)]
pub(crate) struct Folder {
    files: HashMap<Fingerprint, Vec<File>>,
}

impl Folder {
    pub fn insert(&mut self, picture: &Picture, used: Millis) {
        let files = self
            .files
            .entry(Arc::clone(&picture.fingerprint))
            .or_default();
        match files.iter_mut().find(|file| file.shape == picture.shape) {
            Some(file) => file.used = used,
            None => files.push(File {
                shape: picture.shape,
                used,
            }),
        }
    }

    /// Whether it was there.
    pub fn remove(&mut self, picture: &Picture) -> bool {
        let Some(files) = self.files.get_mut(&picture.fingerprint) else {
            return false;
        };
        let before = files.len();
        files.retain(|file| file.shape != picture.shape);
        let was_there = files.len() < before;
        if files.is_empty() {
            self.files.remove(&picture.fingerprint);
        }
        was_there
    }

    pub fn has(&self, picture: &Picture) -> bool {
        (self.shapes(&picture.fingerprint)).any(|shape| shape == picture.shape)
    }

    /// Everything that is there of this genome.
    pub fn shapes(&self, fingerprint: &str) -> impl Iterator<Item = Shape> {
        let files = self.files.get(fingerprint).into_iter().flatten();
        files.map(|file| file.shape)
    }

    /// It's needed right now, so its age begins anew.
    pub fn touch(&mut self, picture: &Picture, now: Millis) {
        if self.has(picture) {
            self.insert(picture, now);
        }
    }

    /// Takes out what may go. `needed` stays in any case. Among unneeded files, the large pictures of a page that was closed go
    /// first whatever their age or the total bytes; all others go once too old or beyond the byte budget, oldest first.
    pub fn tidy(&mut self, needed: &HashSet<Picture>, sizes: &Sizes, now: Millis) -> Vec<Picture> {
        let mut bytes = 0;
        let mut others = Vec::new();
        for (fingerprint, files) in &self.files {
            for file in files {
                bytes += file.shape.bytes();
                let picture = Picture {
                    fingerprint: Arc::clone(fingerprint),
                    shape: file.shape,
                };
                if !needed.contains(&picture) {
                    let is_large = sizes.is_of_one_page(file.shape.pixels);
                    others.push((is_large, file.used, picture.name(), picture));
                }
            }
        }
        // Large pictures first, then oldest use, then by the name, so that the same folder always loses the same files.
        others.sort_unstable_by(|a, b| (!a.0, a.1, &a.2).cmp(&(!b.0, b.1, &b.2)));
        let mut gone = Vec::new();
        for (is_large, used, _, picture) in others {
            // An unneeded large picture doesn't wait for the 14 days or for the 24 MB budget to be crossed.
            if is_large || now.saturating_sub(used) > FILE_LIFE || bytes > FILES {
                bytes -= picture.shape.bytes();
                self.remove(&picture);
                gone.push(picture);
            }
        }
        gone
    }

    /// Takes out everything but what is needed.
    pub fn clear(&mut self, needed: &HashSet<Picture>) -> Vec<Picture> {
        let all = self.files.iter().flat_map(|(fingerprint, files)| {
            files.iter().map(|file| Picture {
                fingerprint: Arc::clone(fingerprint),
                shape: file.shape,
            })
        });
        let gone: Vec<_> = all.filter(|picture| !needed.contains(picture)).collect();
        for picture in &gone {
            self.remove(picture);
        }
        gone
    }
}
