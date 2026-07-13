// Unit tests for the pure logic in `main.rs`. This is a submodule of the crate
// root (declared via `mod tests;`), so it has access to the binary's private
// functions through `use super::*`.

use super::*;

// ── decode_proc_path ──────────────────────────────────────────────────────────

#[test]
fn decode_plain_path_unchanged() {
    assert_eq!(decode_proc_path("/mnt/share"), "/mnt/share");
}

#[test]
fn decode_octal_space() {
    // /proc/mounts encodes space (0x20) as \040
    assert_eq!(decode_proc_path("/mnt/my\\040share"), "/mnt/my share");
}

#[test]
fn decode_octal_tab_and_backslash() {
    // tab = \011, backslash = \134
    assert_eq!(decode_proc_path("a\\011b"), "a\tb");
    assert_eq!(decode_proc_path("a\\134b"), "a\\b");
}

#[test]
fn decode_multiple_escapes() {
    assert_eq!(decode_proc_path("/a\\040b\\040c"), "/a b c");
}

#[test]
fn decode_invalid_escape_passthrough() {
    // Non-octal digits after backslash are emitted verbatim.
    assert_eq!(decode_proc_path("a\\099b"), "a\\099b");
    assert_eq!(decode_proc_path("a\\xyzb"), "a\\xyzb");
}

#[test]
fn decode_trailing_backslash() {
    // A backslash with fewer than 3 following chars is preserved.
    assert_eq!(decode_proc_path("path\\"), "path\\");
    assert_eq!(decode_proc_path("path\\04"), "path\\04");
}

#[test]
fn decode_empty() {
    assert_eq!(decode_proc_path(""), "");
}

// ── escape_markup ─────────────────────────────────────────────────────────────

#[test]
fn escape_markup_specials() {
    assert_eq!(escape_markup("a & b < c > d"), "a &amp; b &lt; c &gt; d");
}

#[test]
fn escape_markup_ampersand_first() {
    // & must be escaped before < and > to avoid double-escaping entities.
    assert_eq!(escape_markup("<&>"), "&lt;&amp;&gt;");
}

#[test]
fn escape_markup_plain_unchanged() {
    assert_eq!(escape_markup("nfs mount failed: timeout"), "nfs mount failed: timeout");
}

// ── expand_tilde ──────────────────────────────────────────────────────────────

#[test]
fn expand_tilde_absolute_path_unchanged() {
    assert_eq!(expand_tilde("/mnt/share"), "/mnt/share");
}

#[test]
fn expand_tilde_no_tilde_prefix() {
    // A tilde not at the start is left alone.
    assert_eq!(expand_tilde("/mnt/~/x"), "/mnt/~/x");
}

#[test]
fn expand_tilde_bare_and_slash() {
    // These depend on $HOME; when set, they must expand accordingly.
    if let Ok(home) = std::env::var("HOME") {
        assert_eq!(expand_tilde("~"), home);
        assert_eq!(expand_tilde("~/nas"), format!("{}/nas", home));
    }
}

#[test]
fn expand_tilde_username_not_expanded() {
    // Only "~" and "~/" are handled; "~user" is left as-is.
    assert_eq!(expand_tilde("~root/x"), "~root/x");
}

// ── parse_history ─────────────────────────────────────────────────────────────

#[test]
fn parse_history_valid_entries() {
    let content = "host:/a\t/mnt/a\tvers=4\nhost:/b\t/mnt/b\t";
    let h = parse_history(content);
    assert_eq!(h.len(), 2);
    assert_eq!(h[0].remote, "host:/a");
    assert_eq!(h[0].local, "/mnt/a");
    assert_eq!(h[0].options, "vers=4");
    assert_eq!(h[1].options, "");
}

#[test]
fn parse_history_missing_options_column() {
    // A line with only remote+local (no third tab) still parses.
    let h = parse_history("host:/a\t/mnt/a");
    assert_eq!(h.len(), 1);
    assert_eq!(h[0].options, "");
}

#[test]
fn parse_history_rejects_empty_required_fields() {
    // Empty remote or empty local drops the entry.
    assert!(parse_history("\t/mnt/a\t").is_empty());
    assert!(parse_history("host:/a\t\t").is_empty());
    assert!(parse_history("\t\t").is_empty());
}

#[test]
fn parse_history_skips_malformed_lines() {
    // Line with no tab at all has no local field → dropped.
    let h = parse_history("garbage\nhost:/a\t/mnt/a\t");
    assert_eq!(h.len(), 1);
    assert_eq!(h[0].remote, "host:/a");
}

#[test]
fn parse_history_empty_input() {
    assert!(parse_history("").is_empty());
}

#[test]
fn parse_history_options_may_contain_tabs_after_split() {
    // splitn(3) means a third field keeps any remaining tabs literally.
    let h = parse_history("host:/a\t/mnt/a\tro\textra");
    assert_eq!(h.len(), 1);
    assert_eq!(h[0].options, "ro\textra");
}

// ── serialize_history ─────────────────────────────────────────────────────────

#[test]
fn serialize_history_basic() {
    let h = vec![
        HistoryEntry { remote: "host:/a".into(), local: "/mnt/a".into(), options: "vers=4".into() },
        HistoryEntry { remote: "host:/b".into(), local: "/mnt/b".into(), options: "".into() },
    ];
    assert_eq!(serialize_history(&h), "host:/a\t/mnt/a\tvers=4\nhost:/b\t/mnt/b\t");
}

#[test]
fn serialize_history_strips_control_chars() {
    let h = vec![HistoryEntry {
        remote: "ho\tst:/a".into(),
        local: "/mn\nt/a".into(),
        options: "ver\rs=4".into(),
    }];
    assert_eq!(serialize_history(&h), "host:/a\t/mnt/a\tvers=4");
}

#[test]
fn serialize_history_empty() {
    assert_eq!(serialize_history(&[]), "");
}

#[test]
fn history_round_trip() {
    let h = vec![
        HistoryEntry { remote: "host:/a".into(), local: "/mnt/a".into(), options: "vers=4,rw".into() },
        HistoryEntry { remote: "host:/b".into(), local: "/mnt/b".into(), options: "".into() },
    ];
    let parsed = parse_history(&serialize_history(&h));
    assert_eq!(parsed.len(), h.len());
    for (a, b) in parsed.iter().zip(h.iter()) {
        assert_eq!(a.remote, b.remote);
        assert_eq!(a.local, b.local);
        assert_eq!(a.options, b.options);
    }
}

// ── apply_push ────────────────────────────────────────────────────────────────

fn entry(remote: &str, local: &str, options: &str) -> HistoryEntry {
    HistoryEntry { remote: remote.into(), local: local.into(), options: options.into() }
}

#[test]
fn apply_push_inserts_at_front() {
    let mut h = vec![entry("host:/a", "/mnt/a", "")];
    apply_push(&mut h, entry("host:/b", "/mnt/b", ""));
    assert_eq!(h.len(), 2);
    assert_eq!(h[0].remote, "host:/b");
    assert_eq!(h[1].remote, "host:/a");
}

#[test]
fn apply_push_dedups_same_remote_and_local() {
    let mut h = vec![
        entry("host:/a", "/mnt/a", "old"),
        entry("host:/b", "/mnt/b", ""),
    ];
    // Re-mounting the same (remote, local) moves it to front and updates options.
    apply_push(&mut h, entry("host:/a", "/mnt/a", "new"));
    assert_eq!(h.len(), 2);
    assert_eq!(h[0].remote, "host:/a");
    assert_eq!(h[0].options, "new");
    assert_eq!(h[1].remote, "host:/b");
}

#[test]
fn apply_push_same_remote_different_local_kept_separate() {
    let mut h = vec![entry("host:/a", "/mnt/a", "")];
    apply_push(&mut h, entry("host:/a", "/mnt/other", ""));
    assert_eq!(h.len(), 2);
}

#[test]
fn apply_push_truncates_to_max_history() {
    let mut h: Vec<HistoryEntry> = (0..MAX_HISTORY)
        .map(|i| entry(&format!("host:/{i}"), &format!("/mnt/{i}"), ""))
        .collect();
    assert_eq!(h.len(), MAX_HISTORY);
    apply_push(&mut h, entry("host:/new", "/mnt/new", ""));
    assert_eq!(h.len(), MAX_HISTORY);
    // Newest is inserted at the front; the oldest (last) entry is dropped.
    assert_eq!(h[0].remote, "host:/new");
    let oldest = format!("host:/{}", MAX_HISTORY - 1);
    assert!(!h.iter().any(|e| e.remote == oldest));
    // The previously-newest entry is still present, now shifted back one slot.
    assert_eq!(h[1].remote, "host:/0");
}
