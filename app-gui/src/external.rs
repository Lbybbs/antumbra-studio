/*
    SPDX-License-Identifier: AGPL-3.0-or-later
    SPDX-FileCopyrightText: 2026 Shomy
*/

//! Runs the external `antumbra` binary and streams its output back to the UI.
//!
//! The external build carries the SLA bypass that is not available in the
//! public sources, so the GUI delegates flashing to it while keeping the
//! native worker as an alternative backend.

use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stream {
    Out,
    Err,
}

pub struct ExternalRun {
    pub child: Child,
    rx: Receiver<(Stream, String)>,
}

impl ExternalRun {
    pub fn exe_name(path: &std::path::Path) -> String {
        path.file_name().unwrap_or_default().to_string_lossy().to_string()
    }

    pub fn spawn(exe: &PathBuf, args: &[String]) -> std::io::Result<Self> {
        let mut child = Command::new(exe)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;

        let (tx, rx) = mpsc::channel();

        if let Some(stdout) = child.stdout.take() {
            let tx = tx.clone();
            std::thread::spawn(move || {
                for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                    let _ = tx.send((Stream::Out, line));
                }
            });
        }

        if let Some(stderr) = child.stderr.take() {
            let tx = tx.clone();
            std::thread::spawn(move || {
                for line in BufReader::new(stderr).lines().map_while(Result::ok) {
                    let _ = tx.send((Stream::Err, line));
                }
            });
        }

        Ok(Self { child, rx })
    }

    /// Non-blocking drain of everything the process printed so far.
    pub fn drain(&self) -> Vec<(Stream, String)> {
        let mut lines = Vec::new();
        while let Ok(line) = self.rx.try_recv() {
            lines.push(line);
        }
        lines
    }

    pub fn finished(&mut self) -> Option<i32> {
        match self.child.try_wait() {
            Ok(Some(status)) => Some(status.code().unwrap_or(-1)),
            _ => None,
        }
    }

    pub fn kill(&mut self) {
        let _ = self.child.kill();
    }
}

/// Strips ANSI escape sequences and carriage returns from a progress line.
pub fn clean(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut chars = line.chars().peekable();

    while let Some(c) = chars.next() {
        if c == '\x1b' {
            // Skip CSI sequences: ESC [ ... final-byte
            if chars.peek() == Some(&'[') {
                chars.next();
                for c in chars.by_ref() {
                    if ('@'..='~').contains(&c) {
                        break;
                    }
                }
            } else {
                chars.next();
            }
        } else if c != '\r' {
            out.push(c);
        }
    }

    out.trim_end().to_string()
}

/// Extracts a percentage from a progress line, if any.
pub fn parse_percent(line: &str) -> Option<f32> {
    let cleaned = clean(line);
    let idx = cleaned.find('%')?;
    let head = &cleaned[..idx];

    let digits: String = head
        .chars()
        .rev()
        .take_while(|c| c.is_ascii_digit())
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();

    digits.parse::<f32>().ok().map(|v| v / 100.0)
}
