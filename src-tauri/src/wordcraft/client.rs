use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use thiserror::Error;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};
use tokio::net::TcpStream;
use tokio::sync::Mutex;
use tokio::time::timeout;

use super::commands::WordCraftCommand;

#[derive(Debug, Error)]
pub enum ControlError {
    #[error("Not connected to WordCraft Control Channel")]
    NotConnected,
    #[error("Connection failed to 127.0.0.1:{0}: {1}")]
    ConnectFailed(u16, String),
    #[error("Authentication failed: {0}")]
    AuthFailed(String),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Request timed out")]
    Timeout,
    #[error("WordCraft returned error for '{command}': {message}")]
    CommandFailed { command: String, message: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionInfo {
    pub connected: bool,
    pub port: u16,
    pub last_error: Option<String>,
}

struct ActiveConnection {
    reader: BufReader<OwnedReadHalf>,
    writer: OwnedWriteHalf,
    port: u16,
}

/// Async NDJSON client for WordCraft's local TCP Control Channel (`127.0.0.1:<port>`).
pub struct ControlClient {
    conn: Mutex<Option<ActiveConnection>>,
    next_id: AtomicU64,
    last_port: Mutex<u16>,
    last_token: Mutex<Option<String>>,
}

impl Default for ControlClient {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Default)]
pub struct SelectionContext {
    pub text: Option<String>,
    pub at_para_start: bool,
    pub style_name: Option<String>,
    pub anchor: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelectedParagraphSlice {
    pub para_idx: usize,
    pub start_off: usize,
    pub end_off: usize,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelectedTextRange {
    pub text: String,
    pub story: String,
    pub slices: Vec<SelectedParagraphSlice>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiTextEdit {
    /// "replace" (spelling correction) or "italic" (italicize foreign term)
    pub kind: String,
    pub original: String,
    pub replacement: Option<String>,
}

impl ControlClient {
    pub fn new() -> Self {
        Self {
            conn: Mutex::new(None),
            next_id: AtomicU64::new(1),
            last_port: Mutex::new(19321),
            last_token: Mutex::new(None),
        }
    }

    pub async fn status(&self) -> ConnectionInfo {
        let guard = self.conn.lock().await;
        let port = *self.last_port.lock().await;
        ConnectionInfo {
            connected: guard.is_some(),
            port,
            last_error: None,
        }
    }

    pub async fn disconnect(&self) {
        let mut guard = self.conn.lock().await;
        *guard = None;
    }

    /// Connect to `127.0.0.1:<port>` and authenticate with the 64-hex control token.
    pub async fn connect(&self, port: u16, token: Option<String>) -> Result<(), ControlError> {
        let addr = format!("127.0.0.1:{port}");
        let stream = timeout(Duration::from_secs(3), TcpStream::connect(&addr))
            .await
            .map_err(|_| ControlError::Timeout)?
            .map_err(|e| ControlError::ConnectFailed(port, e.to_string()))?;

        let (read_half, write_half) = stream.into_split();
        let mut active = ActiveConnection {
            reader: BufReader::new(read_half),
            writer: write_half,
            port,
        };

        if let Some(ref tok) = token {
            let id = self.next_id.fetch_add(1, Ordering::SeqCst);
            let auth_req = json!({
                "id": id,
                "method": "auth",
                "params": { "token": tok }
            });
            let reply = Self::send_raw(&mut active, &auth_req).await?;
            let ok = reply.get("ok").and_then(Value::as_bool).unwrap_or(false);
            if !ok {
                let err_msg = reply
                    .get("error")
                    .map(|e| e.to_string())
                    .unwrap_or_else(|| "Unknown auth error".into());
                return Err(ControlError::AuthFailed(err_msg));
            }
        }

        *self.last_port.lock().await = port;
        *self.last_token.lock().await = token;
        *self.conn.lock().await = Some(active);
        Ok(())
    }

    pub async fn reconnect(&self) -> Result<(), ControlError> {
        let port = *self.last_port.lock().await;
        let token = self.last_token.lock().await.clone();
        self.connect(port, token).await
    }

    /// Execute a single WordCraft command over the active control channel.
    pub async fn execute(&self, cmd: &WordCraftCommand) -> Result<Value, ControlError> {
        let mut guard = self.conn.lock().await;
        let active = guard.as_mut().ok_or(ControlError::NotConnected)?;

        let id = self.next_id.fetch_add(1, Ordering::SeqCst);
        let req = json!({
            "id": id,
            "method": cmd.command,
            "params": cmd.params,
        });

        let reply = match Self::send_raw(active, &req).await {
            Ok(r) => r,
            Err(e) => {
                // Drop broken connection so UI reflects disconnected state.
                *guard = None;
                return Err(e);
            }
        };

        let ok = reply.get("ok").and_then(Value::as_bool).unwrap_or(true);
        if !ok {
            let msg = reply
                .get("error")
                .map(|v| v.to_string())
                .unwrap_or_else(|| "Command rejected".into());
            return Err(ControlError::CommandFailed {
                command: cmd.command.clone(),
                message: msg,
            });
        }

        Ok(reply.get("result").cloned().unwrap_or(Value::Null))
    }

    /// Execute a sequence of commands atomically under a single connection lock,
    /// with one automatic reconnect attempt if the TCP stream dropped.
    pub async fn execute_batch(
        &self,
        commands: &[WordCraftCommand],
    ) -> Result<Vec<Value>, ControlError> {
        match self.execute_batch_once(commands).await {
            Ok(res) => Ok(res),
            Err(ControlError::NotConnected)
            | Err(ControlError::Io(_))
            | Err(ControlError::ConnectFailed(_, _)) => {
                // Attempt one transparent reconnect if we have a saved port/token.
                if self.last_token.lock().await.is_some() && self.reconnect().await.is_ok() {
                    self.execute_batch_once(commands).await
                } else {
                    Err(ControlError::NotConnected)
                }
            }
            Err(e) => Err(e),
        }
    }

    async fn execute_batch_once(
        &self,
        commands: &[WordCraftCommand],
    ) -> Result<Vec<Value>, ControlError> {
        let mut guard = self.conn.lock().await;
        let active = guard.as_mut().ok_or(ControlError::NotConnected)?;

        let mut results = Vec::with_capacity(commands.len());
        for cmd in commands {
            let id = self.next_id.fetch_add(1, Ordering::SeqCst);
            let req = json!({
                "id": id,
                "method": cmd.command,
                "params": cmd.params,
            });

            let reply = match Self::send_raw(active, &req).await {
                Ok(r) => r,
                Err(e) => {
                    *guard = None;
                    return Err(e);
                }
            };

            let ok = reply.get("ok").and_then(Value::as_bool).unwrap_or(true);
            if !ok {
                let msg = reply
                    .get("error")
                    .map(|v| v.to_string())
                    .unwrap_or_else(|| "Command rejected".into());
                return Err(ControlError::CommandFailed {
                    command: cmd.command.clone(),
                    message: msg,
                });
            }

            results.push(reply.get("result").cloned().unwrap_or(Value::Null));
        }
        Ok(results)
    }

    /// Passive TCP liveness check that sends ZERO commands to WordCraft,
    /// avoiding triggering WordCraft's `scroll-to-caret` while the user is scrolling.
    pub async fn check_alive_passive(&self) -> bool {
        let mut guard = self.conn.lock().await;
        let Some(active) = guard.as_mut() else {
            return false;
        };
        let mut buf = [0u8; 1];
        match active.reader.get_ref().try_read(&mut buf) {
            Ok(0) => {
                // Clean EOF: WordCraft closed the connection.
                *guard = None;
                false
            }
            Ok(_) => true,
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => true,
            Err(_) => {
                *guard = None;
                false
            }
        }
    }

    pub async fn ping(&self) -> bool {
        self.execute(&WordCraftCommand::styles_list()).await.is_ok()
    }

    /// Query current selection context (text, offset-0 flag, style name, and caret anchor)
    /// from `document.selection`. Uses `execute_batch` so it auto-reconnects if needed.
    pub async fn get_selection_context(&self) -> SelectionContext {
        let Ok(results) = self
            .execute_batch(&[WordCraftCommand::document_selection()])
            .await
        else {
            return SelectionContext::default();
        };
        let Some(res) = results.first() else {
            return SelectionContext::default();
        };
        let text = res
            .get("text")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToString::to_string);
        let anchor = res.get("anchor").cloned();
        let at_para_start = anchor
            .as_ref()
            .and_then(|a| a.get("off"))
            .and_then(Value::as_u64)
            .map(|off| off == 0)
            .unwrap_or(false);
        let style_name = res
            .get("format")
            .and_then(|f| f.get("styleName"))
            .and_then(Value::as_str)
            .map(ToString::to_string);
        SelectionContext {
            text,
            at_para_start,
            style_name,
            anchor,
        }
    }

    /// Inspect the live document structure up to the current caret paragraph so
    /// Heading 2..4 & Captions always number according to the BAB the cursor is in.
    pub async fn sync_counter_at_caret(
        &self,
        anchor: Option<&Value>,
    ) -> Option<crate::templates::DocumentCounter> {
        let caret_para_idx = anchor?
            .get("path")?
            .as_array()?
            .first()?
            .as_u64()? as usize;
        let results = self
            .execute_batch(&[WordCraftCommand::new(
                "document.inspect",
                json!({ "text": true }),
            )])
            .await
            .ok()?;
        let blocks = results.first()?.get("blocks")?.as_array()?;
        Some(crate::templates::DocumentCounter::sync_from_blocks(
            blocks,
            caret_para_idx,
        ))
    }

    /// Re-number any out-of-order Heading 1..4 prefixes across the document
    /// (e.g. `1.2.1` -> `1.3.1` after inserting `1.3` above it) while restoring the caret.
    pub async fn renumber_headings_preserve_caret(
        &self,
        tpl: &crate::templates::TemplateConfig,
    ) {
        let post_ctx = self.get_selection_context().await;
        let Ok(results) = self
            .execute_batch(&[WordCraftCommand::new(
                "document.inspect",
                json!({ "text": true }),
            )])
            .await
        else {
            return;
        };
        let Some(blocks) = results.first().and_then(|r| r.get("blocks")).and_then(Value::as_array) else {
            return;
        };
        let mut cmds = crate::templates::build_renumber_commands(blocks, tpl);
        if cmds.is_empty() {
            return;
        }
        if let Some(pos) = post_ctx.anchor.as_ref() {
            if pos.get("story").and_then(Value::as_str) == Some("body") {
                cmds.push(WordCraftCommand::new("caret.set", json!({ "pos": pos })));
            }
        }
        let _ = self.execute_batch(&cmds).await;
    }

    /// Ensure `Body 0`..`Body 9` and `Daftar Pustaka` styles exist and match the active template.
    pub async fn ensure_custom_styles(
        &self,
        tpl: &crate::templates::TemplateConfig,
        force_update: bool,
    ) {
        let Ok(results) = self.execute_batch(&[WordCraftCommand::styles_list()]).await else {
            return;
        };
        let mut existing = std::collections::HashSet::new();
        if let Some(arr) = results.first().and_then(Value::as_array) {
            for item in arr {
                if let Some(name) = item.get("name").and_then(Value::as_str) {
                    existing.insert(name.to_string());
                }
            }
        }
        if !force_update && existing.contains("Body 1") && existing.contains("Daftar Pustaka") {
            return;
        }
        let cmds = crate::templates::build_custom_body_styles(tpl, &existing);
        if !cmds.is_empty() {
            let _ = self.execute_batch(&cmds).await;
        }
    }

    /// Strip any leading heading number prefix (e.g. `1.1\t`, `BAB I`) from the
    /// paragraph at `anchor` when converting a heading back to plain Normal text (`Ctrl+0`).
    pub async fn strip_heading_prefix_at_caret(&self, anchor: Option<&Value>) {
        let Some(caret_para_idx) = anchor
            .and_then(|a| a.get("path"))
            .and_then(Value::as_array)
            .and_then(|p| p.first())
            .and_then(Value::as_u64)
            .map(|n| n as usize)
        else {
            return;
        };
        let Ok(results) = self
            .execute_batch(&[WordCraftCommand::new(
                "document.inspect",
                json!({ "text": true }),
            )])
            .await
        else {
            return;
        };
        let Some(blocks) = results
            .first()
            .and_then(|r| r.get("blocks"))
            .and_then(Value::as_array)
        else {
            return;
        };
        let cmds = crate::templates::build_strip_heading_prefix_commands(blocks, caret_para_idx);
        if !cmds.is_empty() {
            let _ = self.execute_batch(&cmds).await;
        }
    }

    /// Read the currently blocked text range (single or multi-paragraph) with exact UTF-8 byte
    /// offsets so AI Spelling & Italic edits can be applied surgically without shifting layout.
    pub async fn get_selected_text_range(&self) -> Result<SelectedTextRange, String> {
        let sel_res = self
            .execute_batch(&[WordCraftCommand::document_selection()])
            .await
            .map_err(|e| e.to_string())?;
        let sel = sel_res
            .first()
            .ok_or_else(|| "Gagal membaca seleksi dari WordCraft".to_string())?;

        let raw_text = sel
            .get("text")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim();
        if raw_text.is_empty() {
            return Err(
                "Blok teks terlebih dahulu di WordCraft sebelum menjalankan AI Spelling / Italic."
                    .to_string(),
            );
        }

        let anchor = sel.get("anchor").ok_or("Posisi anchor seleksi tidak ditemukan")?;
        let focus = sel.get("focus").unwrap_or(anchor);
        let story = anchor
            .get("story")
            .and_then(Value::as_str)
            .unwrap_or("body")
            .to_string();

        let p1 = anchor
            .get("path")
            .and_then(Value::as_array)
            .and_then(|a| a.first())
            .and_then(Value::as_u64)
            .ok_or("Indeks paragraf anchor tidak valid")? as usize;
        let o1 = anchor.get("off").and_then(Value::as_u64).unwrap_or(0) as usize;

        let p2 = focus
            .get("path")
            .and_then(Value::as_array)
            .and_then(|a| a.first())
            .and_then(Value::as_u64)
            .unwrap_or(p1 as u64) as usize;
        let o2 = focus.get("off").and_then(Value::as_u64).unwrap_or(o1 as u64) as usize;

        let ((start_p, start_o), (end_p, end_o)) = if (p1, o1) <= (p2, o2) {
            ((p1, o1), (p2, o2))
        } else {
            ((p2, o2), (p1, o1))
        };

        let insp_res = self
            .execute_batch(&[WordCraftCommand::new(
                "document.inspect",
                json!({ "text": true }),
            )])
            .await
            .map_err(|e| e.to_string())?;
        let blocks = insp_res
            .first()
            .and_then(|r| r.get("blocks"))
            .and_then(Value::as_array)
            .ok_or("Gagal membaca struktur paragraf dokumen")?;

        let mut slices = Vec::new();
        for idx in start_p..=end_p {
            let Some(block) = blocks.get(idx) else {
                continue;
            };
            let full_text = block.get("text").and_then(Value::as_str).unwrap_or("");
            let leading_objects = block
                .get("objects")
                .and_then(Value::as_array)
                .map(|objs| {
                    objs.iter()
                        .filter(|o| {
                            o.get("textAt").and_then(Value::as_u64) == Some(0)
                                && o.get("textLen").and_then(Value::as_u64) == Some(0)
                        })
                        .count()
                })
                .unwrap_or(0);
            let base_sentinel = leading_objects * 3;

            let mut local_start = if idx == start_p {
                start_o.saturating_sub(base_sentinel).min(full_text.len())
            } else {
                0
            };
            let mut local_end = if idx == end_p {
                end_o.saturating_sub(base_sentinel).min(full_text.len())
            } else {
                full_text.len()
            };

            while local_start > 0 && !full_text.is_char_boundary(local_start) {
                local_start -= 1;
            }
            while local_end < full_text.len() && !full_text.is_char_boundary(local_end) {
                local_end += 1;
            }
            if local_end < local_start {
                local_end = local_start;
            }

            let slice_text = full_text[local_start..local_end].to_string();
            if !slice_text.is_empty() {
                slices.push(SelectedParagraphSlice {
                    para_idx: idx,
                    start_off: base_sentinel + local_start,
                    end_off: base_sentinel + local_end,
                    text: slice_text,
                });
            }
        }

        if slices.is_empty() {
            return Err("Teks yang diblok kosong atau tidak dapat dipetakan.".to_string());
        }

        let combined = slices
            .iter()
            .map(|s| s.text.as_str())
            .collect::<Vec<_>>()
            .join("\n");

        Ok(SelectedTextRange {
            text: combined,
            story,
            slices,
        })
    }

    /// Apply AI spelling replacements and/or italic terms precisely inside the selected range.
    pub async fn apply_ai_edits(
        &self,
        story: &str,
        slices: &[SelectedParagraphSlice],
        edits: &[AiTextEdit],
    ) -> Result<usize, String> {
        let (cmds, applied_count) = build_ai_edit_commands(story, slices, edits);
        if cmds.is_empty() {
            return Ok(0);
        }
        self.execute_batch(&cmds)
            .await
            .map_err(|e| e.to_string())?;
        Ok(applied_count)
    }

    async fn send_raw(active: &mut ActiveConnection, payload: &Value) -> Result<Value, ControlError> {
        let mut line = serde_json::to_string(payload)?;
        line.push('\n');
        timeout(Duration::from_secs(3), active.writer.write_all(line.as_bytes()))
            .await
            .map_err(|_| ControlError::Timeout)??;
        timeout(Duration::from_secs(3), active.writer.flush())
            .await
            .map_err(|_| ControlError::Timeout)??;

        let mut resp_line = String::new();
        let bytes = timeout(Duration::from_secs(5), active.reader.read_line(&mut resp_line))
            .await
            .map_err(|_| ControlError::Timeout)??;
        if bytes == 0 {
            return Err(ControlError::ConnectFailed(
                active.port,
                "Connection closed by WordCraft".into(),
            ));
        }

        let parsed: Value = serde_json::from_str(resp_line.trim())?;
        Ok(parsed)
    }
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Find all non-overlapping UTF-8 byte spans of `needle` inside `haystack`, respecting
/// word boundaries whenever `needle` starts/ends with an alphanumeric character.
fn find_word_matches(haystack: &str, needle: &str) -> Vec<(usize, usize)> {
    let needle = needle.trim();
    if needle.is_empty() || needle.len() > haystack.len() {
        return vec![];
    }
    let starts_word = needle.chars().next().map(is_word_char).unwrap_or(false);
    let ends_word = needle.chars().last().map(is_word_char).unwrap_or(false);

    let mut matches = Vec::new();
    let mut search_from = 0;
    while let Some(rel) = haystack[search_from..].find(needle) {
        let start = search_from + rel;
        let end = start + needle.len();

        let left_ok = !starts_word
            || haystack[..start]
                .chars()
                .next_back()
                .map(|c| !is_word_char(c))
                .unwrap_or(true);
        let right_ok = !ends_word
            || haystack[end..]
                .chars()
                .next()
                .map(|c| !is_word_char(c))
                .unwrap_or(true);

        if left_ok && right_ok {
            matches.push((start, end));
            search_from = end;
        } else {
            let step = haystack[start..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
            search_from = start + step;
        }
    }
    matches
}

/// Build reverse-ordered WordCraft `select.range` + (`text.insert` | `format.italic`) commands
/// so edits never shift byte offsets of earlier spans in the same paragraph.
pub fn build_ai_edit_commands(
    story: &str,
    slices: &[SelectedParagraphSlice],
    edits: &[AiTextEdit],
) -> (Vec<WordCraftCommand>, usize) {
    let mut cmds = Vec::new();
    let mut total_applied = 0usize;

    for slice in slices {
        // Collect candidate spans: (local_start, local_end, kind, replacement)
        let mut candidates: Vec<(usize, usize, &str, Option<&str>)> = Vec::new();
        for edit in edits {
            let orig = edit.original.trim();
            if orig.is_empty() {
                continue;
            }
            if edit.kind == "replace" {
                let Some(rep) = edit.replacement.as_deref() else {
                    continue;
                };
                if rep == orig {
                    continue;
                }
                for (s, e) in find_word_matches(&slice.text, orig) {
                    candidates.push((s, e, "replace", Some(rep)));
                }
            } else if edit.kind == "italic" {
                for (s, e) in find_word_matches(&slice.text, orig) {
                    candidates.push((s, e, "italic", None));
                }
            }
        }

        // Prefer longer matches first when deduplicating overlapping spans.
        candidates.sort_by(|a, b| (b.1 - b.0).cmp(&(a.1 - a.0)).then(a.0.cmp(&b.0)));
        let mut accepted: Vec<(usize, usize, &str, Option<&str>)> = Vec::new();
        for cand in candidates {
            let overlaps = accepted.iter().any(|acc| cand.0 < acc.1 && acc.0 < cand.1);
            if !overlaps {
                accepted.push(cand);
            }
        }

        // Sort strictly right-to-left (descending start offset) so byte offsets stay valid.
        accepted.sort_by(|a, b| b.0.cmp(&a.0));

        for (local_start, local_end, kind, replacement) in accepted {
            let abs_start = slice.start_off + local_start;
            let abs_end = slice.start_off + local_end;
            cmds.push(WordCraftCommand::new(
                "select.range",
                json!({
                    "anchor": { "off": abs_start, "path": [slice.para_idx], "story": story },
                    "focus": { "off": abs_end, "path": [slice.para_idx], "story": story }
                }),
            ));
            if kind == "replace" {
                if let Some(rep) = replacement {
                    cmds.push(WordCraftCommand::insert_text(rep));
                    total_applied += 1;
                }
            } else if kind == "italic" {
                cmds.push(WordCraftCommand::italic(true));
                total_applied += 1;
            }
        }
    }

    if !cmds.is_empty() {
        cmds.push(WordCraftCommand::collapse_selection(true));
    }

    (cmds, total_applied)
}

#[cfg(test)]
mod ai_edit_tests {
    use super::*;

    #[test]
    fn word_boundary_prevents_partial_word_matches() {
        let text = "Metode ini menggunakan in situ dan machine learning secara real-time.";
        assert_eq!(find_word_matches(text, "in"), vec![(23, 25)]);
        assert_eq!(find_word_matches(text, "machine learning"), vec![(35, 51)]);
        assert_eq!(find_word_matches(text, "real-time"), vec![(59, 68)]);
    }

    #[test]
    fn ai_edits_are_ordered_right_to_left_and_non_overlapping() {
        let slices = vec![SelectedParagraphSlice {
            para_idx: 3,
            start_off: 10,
            end_off: 66,
            text: "Analisa data machine learning dilakukan secar real-time.".into(),
        }];
        let edits = vec![
            AiTextEdit {
                kind: "replace".into(),
                original: "Analisa".into(),
                replacement: Some("Analisis".into()),
            },
            AiTextEdit {
                kind: "italic".into(),
                original: "machine learning".into(),
                replacement: None,
            },
            AiTextEdit {
                kind: "replace".into(),
                original: "secar".into(),
                replacement: Some("secara".into()),
            },
            AiTextEdit {
                kind: "italic".into(),
                original: "real-time".into(),
                replacement: None,
            },
        ];

        let (cmds, count) = build_ai_edit_commands("body", &slices, &edits);
        assert_eq!(count, 4);
        // 4 edits * 2 commands + 1 trailing select.collapse = 9
        assert_eq!(cmds.len(), 9);
        // First edit applied must be the rightmost one ("real-time" at 10 + 46 = 56)
        assert_eq!(cmds[0].params["anchor"]["off"], 56);
        assert_eq!(cmds[1].command, "format.italic");
        // Last edit before collapse must be the leftmost one ("Analisa" at 10 + 0 = 10)
        assert_eq!(cmds[6].params["anchor"]["off"], 10);
        assert_eq!(cmds[7].command, "text.insert");
        assert_eq!(cmds[7].params["text"], "Analisis");
    }
}
