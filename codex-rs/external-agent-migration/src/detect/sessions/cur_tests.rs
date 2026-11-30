use super::*;
use codex_protocol::ThreadId;
use pretty_assertions::assert_eq;
use std::fs::FileTimes;
use std::fs::OpenOptions;
use std::process::Command;
use std::process::Stdio;
use std::time::Duration;
use std::time::Instant;
use std::time::SystemTime;
use tempfile::TempDir;

// These tests construct punctuation deliberately. Ambient TMPDIR punctuation
// must not add another encoded ancestor to those original fixture shapes.
fn cur_fixture_root() -> TempDir {
    #[cfg(unix)]
    let parent = PathBuf::from("/tmp")
        .canonicalize()
        .expect("system temporary directory");
    #[cfg(windows)]
    let parent = PathBuf::from(std::env::var_os("SystemRoot").expect("Windows system directory"))
        .join("Temp");
    #[cfg(not(any(unix, windows)))]
    let parent = std::env::temp_dir();

    tempfile::Builder::new()
        .prefix("codexcur")
        .tempdir_in(parent)
        .expect("private CUR fixture directory")
}

#[test]
fn fixture_roots_ignore_punctuated_temporary_ancestors() {
    // Only the child receives this environment; parallel cases retain theirs.
    let ambient = TempDir::new().expect("ambient tempdir");
    let punctuated = ambient.path().join("cur-parent-with-dashes");
    fs::create_dir(&punctuated).expect("punctuated temporary ancestor");
    let case = "detect::sessions::cur::tests::detects_cur_transcript_with_project_cwd";
    let mut child = Command::new(std::env::current_exe().expect("current test executable"))
        .args(["--exact", case, "--nocapture", "--color", "never"])
        .env("TMPDIR", &punctuated)
        .env("TMP", &punctuated)
        .env("TEMP", &punctuated)
        .env_remove("TEST_SHARD_INDEX")
        .env_remove("TEST_TOTAL_SHARDS")
        .env_remove("TEST_SHARD_STATUS_FILE")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("fixture subprocess");
    let deadline = Instant::now() + Duration::from_secs(20);
    while child
        .try_wait()
        .expect("fixture subprocess status")
        .is_none()
    {
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            panic!("fixture subprocess exceeded its 20-second control deadline");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let output = child.wait_with_output().expect("fixture subprocess output");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{output:?}");
    assert!(stdout.contains(case), "{output:?}");
    assert!(
        stdout.contains("1 passed; 0 failed; 0 ignored"),
        "{output:?}"
    );
}

#[test]
fn detects_cur_transcript_with_project_cwd() {
    let root = cur_fixture_root();
    let project_root = root.path().join("workspace with.dots_and-dashes");
    fs::create_dir_all(&project_root).expect("project root");
    let external_agent_home = root.path().join(".external");
    let encoded_project = encode_project_path(&project_root);
    let transcript = write_transcript(
        &external_agent_home,
        &encoded_project,
        "a-session",
        "first request",
    );

    let sessions =
        detect_recent_cur_sessions(&external_agent_home, root.path()).expect("detect sessions");

    assert_eq!(
        sessions,
        vec![ExternalAgentSessionMigration {
            path: transcript,
            cwd: project_root,
            title: Some("first request".to_string()),
        }]
    );
}

#[test]
fn detects_projectless_cur_transcript_without_embedded_metadata() {
    let root = cur_fixture_root();
    let external_agent_home = root.path().join(".cursor");
    let transcript = write_transcript(
        &external_agent_home,
        "empty-window",
        "projectless-session",
        "first request",
    );

    let sessions =
        detect_recent_cur_sessions(&external_agent_home, root.path()).expect("detect sessions");

    assert_eq!(
        sessions,
        vec![ExternalAgentSessionMigration {
            path: transcript,
            cwd: root.path().to_path_buf(),
            title: Some("first request".to_string()),
        }]
    );
}

#[test]
fn resolves_projectless_cur_cwd_from_relative_home() {
    let current_dir = std::env::current_dir().expect("current dir");

    assert_eq!(
        cur_project_cwd(
            Path::new(".cursor/projects/empty-window"),
            Path::new(".cursor"),
        ),
        Some(current_dir)
    );
}

#[test]
fn detects_cur_transcript_with_embedded_unc_cwd() {
    let root = cur_fixture_root();
    let external_agent_home = root.path().join(".external");
    let encoded_project = "server-share-repo";
    let unc_cwd = PathBuf::from(r"\\server\share\repo");
    let transcript = external_agent_home
        .join("projects")
        .join(encoded_project)
        .join("agent-transcripts")
        .join("unc-session/unc-session.jsonl");
    fs::create_dir_all(transcript.parent().expect("transcript parent"))
        .expect("transcript directory");
    fs::write(
        &transcript,
        [
            serde_json::json!({
                "cwd": unc_cwd,
                "role": "user",
                "timestamp_ms": 1_800_000_000_000_i64,
                "message": {
                    "content": [{
                        "type": "text",
                        "text": "<user_query>first request</user_query>",
                    }],
                },
            })
            .to_string(),
            serde_json::json!({
                "role": "assistant",
                "message": {
                    "content": [{"type": "text", "text": "first answer"}],
                },
            })
            .to_string(),
        ]
        .join("\n"),
    )
    .expect("transcript");

    assert_eq!(
        detect_recent_cur_sessions(&external_agent_home, root.path()).expect("detect sessions"),
        vec![ExternalAgentSessionMigration {
            path: transcript,
            cwd: unc_cwd,
            title: Some("first request".to_string()),
        }]
    );
}

#[test]
fn skips_cur_subagent_transcripts() {
    let root = cur_fixture_root();
    let project_root = root.path().join("workspace");
    fs::create_dir_all(&project_root).expect("project root");
    let external_agent_home = root.path().join(".external");
    let encoded_project = encode_project_path(&project_root);
    let transcript = write_transcript(
        &external_agent_home,
        &encoded_project,
        "main-session",
        "first request",
    );
    let subagent_transcript = external_agent_home
        .join("projects")
        .join(&encoded_project)
        .join("agent-transcripts")
        .join("main-session/subagents/worker/worker.jsonl");
    fs::create_dir_all(
        subagent_transcript
            .parent()
            .expect("subagent transcript parent"),
    )
    .expect("subagent transcript directory");
    fs::write(&subagent_transcript, transcript_contents("first request"))
        .expect("subagent transcript");

    let sessions =
        detect_recent_cur_sessions(&external_agent_home, root.path()).expect("detect sessions");

    assert_eq!(
        sessions,
        vec![ExternalAgentSessionMigration {
            path: transcript,
            cwd: project_root,
            title: Some("first request".to_string()),
        }]
    );
}

#[test]
fn rejects_ambiguous_encoded_project_cwd() {
    let root = cur_fixture_root();
    let nested_project = root.path().join("workspace").join("nested");
    let hyphenated_project = root.path().join("workspace-nested");
    fs::create_dir_all(&nested_project).expect("nested project");
    fs::create_dir_all(&hyphenated_project).expect("hyphenated project");

    assert_eq!(
        decode_cur_project_path(&encode_project_path(&nested_project)),
        None
    );
}

#[test]
fn resolves_cur_project_names_with_common_separators() {
    for (project_name, encoded_name) in [
        ("project", "project"),
        ("my-project", "my-project"),
        ("my--project", "my-project"),
        ("my project", "my-project"),
        ("my.project", "my-project"),
        ("my..project", "my-project"),
        ("my_project", "my-project"),
        ("my+project", "my-project"),
        ("my@project", "my-project"),
        ("my&project", "my-project"),
        ("my-awesome-project", "my-awesome-project"),
        ("my-awesome-cool-project", "my-awesome-cool-project"),
    ] {
        let root = cur_fixture_root();
        let project = root.path().join(project_name);
        fs::create_dir_all(&project).expect("project root");
        let encoded = format!("{}-{encoded_name}", encode_project_path(root.path()));

        assert_eq!(decode_cur_project_path(&encoded), Some(project));
    }
}

#[test]
fn rejects_ambiguous_cur_project_without_a_direct_match() {
    let root = cur_fixture_root();
    for project_name in ["my-project", "my project", "my+project"] {
        fs::create_dir_all(root.path().join(project_name)).expect("project root");
    }
    let encoded = format!("{}-my-project", encode_project_path(root.path()));

    assert_eq!(decode_cur_project_path(&encoded), None);
}

#[test]
fn rejects_ambiguous_cur_project_with_punctuated_ancestor() {
    let root = cur_fixture_root();
    let punctuated_ancestor = root.path().join("a-b").join("c");
    let punctuated_leaf = root.path().join("a").join("b-c");
    fs::create_dir_all(&punctuated_ancestor).expect("punctuated ancestor project");
    fs::create_dir_all(&punctuated_leaf).expect("punctuated leaf project");
    let encoded = encode_project_path(&punctuated_ancestor);

    assert_eq!(encoded, encode_project_path(&punctuated_leaf));
    assert_eq!(decode_cur_project_path(&encoded), None);
}

#[test]
fn rejects_ambiguous_cur_project_with_multiple_punctuated_ancestors() {
    for (first, second) in [
        (&["a-b", "c-d", "e"][..], &["a", "b", "c", "d-e"][..]),
        (&["a-b", "c-d"][..], &["a", "b", "c", "d"][..]),
    ] {
        let root = cur_fixture_root();
        let first = first
            .iter()
            .fold(root.path().to_path_buf(), |path, component| {
                path.join(component)
            });
        let second = second
            .iter()
            .fold(root.path().to_path_buf(), |path, component| {
                path.join(component)
            });
        fs::create_dir_all(&first).expect("first project");
        fs::create_dir_all(&second).expect("second project");
        let encoded = encode_project_path(&first);

        assert_eq!(encoded, encode_project_path(&second));
        assert_eq!(decode_cur_project_path(&encoded), None);
    }
}

#[test]
fn parses_windows_cursor_fixture_project_directory() {
    assert_eq!(
        decode_cur_windows_project_drive("C--Users-fixture-Cursor"),
        Some(('C', "-Users-fixture-Cursor"))
    );
    assert_eq!(
        decode_cur_windows_project_drive("C-Users-fixture-Cursor"),
        Some(('C', "Users-fixture-Cursor"))
    );
    assert_eq!(decode_cur_windows_project_drive("1-Users-fixture"), None);
}

#[test]
fn ignores_cur_sessions_older_than_import_window() {
    let root = cur_fixture_root();
    let project_root = root.path().join("workspace");
    fs::create_dir_all(&project_root).expect("project root");
    let external_agent_home = root.path().join(".external");
    let transcript = write_transcript(
        &external_agent_home,
        &encode_project_path(&project_root),
        "old-session",
        "old request",
    );
    set_modified_at(
        &transcript,
        SystemTime::UNIX_EPOCH + Duration::from_secs(/*secs*/ 1),
    );

    assert!(
        detect_recent_cur_sessions(&external_agent_home, root.path())
            .expect("detect sessions")
            .is_empty()
    );
}

#[test]
fn detects_cur_sessions_in_batches_and_redetects_modified_imports() {
    let root = cur_fixture_root();
    let project_root = root.path().join("workspace");
    fs::create_dir_all(&project_root).expect("project root");
    let external_agent_home = root.path().join(".external");
    let encoded_project = encode_project_path(&project_root);
    let modified_at = SystemTime::now();
    let mut expected = Vec::new();
    let default_limits = ExternalAgentSessionImportLimits::default();
    for index in 0..=default_limits.max_sessions {
        let session_id = format!("session-{index:02}");
        let title = format!("request {index}");
        let path = write_transcript(&external_agent_home, &encoded_project, &session_id, &title);
        set_modified_at(
            &path,
            modified_at - Duration::from_secs(/*secs*/ index as u64),
        );
        expected.push(ExternalAgentSessionMigration {
            path,
            cwd: project_root.clone(),
            title: Some(title),
        });
    }
    let oldest_session = expected.pop().expect("oldest session");

    let sessions =
        detect_recent_cur_sessions(&external_agent_home, root.path()).expect("detect sessions");

    assert_eq!(sessions, expected);
    for session in &sessions {
        crate::sessions::ledger::record_imported_session(
            root.path(),
            &session.path,
            ThreadId::new(),
        )
        .expect("record import");
    }

    assert_eq!(
        detect_recent_cur_sessions(&external_agent_home, root.path()).expect("detect sessions"),
        vec![oldest_session.clone()]
    );
    crate::sessions::ledger::record_imported_session(
        root.path(),
        &oldest_session.path,
        ThreadId::new(),
    )
    .expect("record oldest import");
    assert!(
        detect_recent_cur_sessions(&external_agent_home, root.path())
            .expect("detect sessions")
            .is_empty()
    );

    let modified_session = &expected[0];
    let updated_record = serde_json::json!({
        "role": "assistant",
        "message": {
            "content": [{"type": "text", "text": "updated answer"}],
        },
    })
    .to_string();
    fs::write(
        &modified_session.path,
        format!(
            "{}\n{updated_record}",
            transcript_contents(modified_session.title.as_deref().expect("session title"))
        ),
    )
    .expect("update transcript");
    set_modified_at(
        &modified_session.path,
        SystemTime::now() + Duration::from_secs(/*secs*/ 1),
    );

    assert_eq!(
        detect_recent_cur_sessions(&external_agent_home, root.path()).expect("detect sessions"),
        vec![modified_session.clone()]
    );
}

fn write_transcript(
    external_agent_home: &Path,
    encoded_project: &str,
    session_id: &str,
    first_request: &str,
) -> PathBuf {
    let transcript = external_agent_home
        .join("projects")
        .join(encoded_project)
        .join("agent-transcripts")
        .join(session_id)
        .join(format!("{session_id}.jsonl"));
    fs::create_dir_all(transcript.parent().expect("transcript parent"))
        .expect("transcript directory");
    fs::write(&transcript, transcript_contents(first_request)).expect("transcript");
    transcript
}

fn transcript_contents(first_request: &str) -> String {
    [
        serde_json::json!({
            "role": "user",
            "message": {
                "content": [{
                    "type": "text",
                    "text": format!("<user_query>{first_request}</user_query>"),
                }],
            },
        })
        .to_string(),
        serde_json::json!({
            "role": "assistant",
            "message": {
                "content": [{"type": "text", "text": "first answer"}],
            },
        })
        .to_string(),
    ]
    .join("\n")
}

fn set_modified_at(path: &Path, modified_at: SystemTime) {
    OpenOptions::new()
        .write(true)
        .open(path)
        .expect("open transcript")
        .set_times(FileTimes::new().set_modified(modified_at))
        .expect("set transcript modified time");
}

#[cfg(windows)]
fn encode_project_path(path: &Path) -> String {
    path.to_string_lossy().replace([':', '\\', '/'], "-")
}

#[cfg(not(windows))]
fn encode_project_path(path: &Path) -> String {
    path.to_string_lossy()
        .trim_start_matches('/')
        .replace('/', "-")
}
