use crate::config::HeaderItemKind;
use crate::tui::status::{HeaderInputs, abbreviate_workspace, build_header_layout};
use std::path::Path;

const HOME: &str = "/home/alice";

/// Builds header inputs for the workspace under the test home directory with
/// telemetry disabled so tests exercise the workspace/model width budget.
fn header_inputs<'a>(
    workspace: &'a Path,
    model: &'a str,
    items: &'a [HeaderItemKind],
) -> HeaderInputs<'a> {
    HeaderInputs {
        workspace,
        home: Some(Path::new(HOME)),
        model,
        usage: None,
        rate: "",
        active_run: false,
        items,
    }
}

fn workspace_segment_text(width: u16, workspace: &Path, model: &str) -> String {
    let layout = build_header_layout(
        &header_inputs(
            workspace,
            model,
            &[HeaderItemKind::Workspace, HeaderItemKind::Model],
        ),
        width,
    );
    layout
        .segments
        .iter()
        .find(|segment| segment.kind == HeaderItemKind::Workspace)
        .expect("header keeps a workspace segment")
        .text
        .clone()
}

#[test]
fn abbreviate_workspace_collapses_home_prefix_and_intermediate_directories() {
    assert_eq!(
        abbreviate_workspace(
            Path::new("/home/alice/WorkSpace/merry"),
            Some(Path::new(HOME)),
        ),
        "~/W/merry"
    );
}

#[test]
fn abbreviate_workspace_without_home_prefix_abbreviates_every_intermediate_directory() {
    assert_eq!(
        abbreviate_workspace(Path::new("/usr/local/share/merry"), None),
        "/u/l/s/merry"
    );
}

#[test]
fn abbreviate_workspace_keeps_hidden_directories_recognizable() {
    assert_eq!(
        abbreviate_workspace(
            Path::new("/home/alice/.config/merry"),
            Some(Path::new(HOME)),
        ),
        "~/.c/merry"
    );
}

#[test]
fn abbreviate_workspace_preserves_shallow_paths_and_bare_home() {
    assert_eq!(abbreviate_workspace(Path::new("/repo"), None), "/repo");
    assert_eq!(abbreviate_workspace(Path::new("/"), None), "/");
    assert_eq!(
        abbreviate_workspace(Path::new(HOME), Some(Path::new(HOME))),
        "~"
    );
}

#[test]
fn abbreviate_workspace_keeps_relative_traversals_intact() {
    assert_eq!(
        abbreviate_workspace(Path::new("deps/../merry"), None),
        "d/../merry"
    );
}

#[test]
fn narrow_header_prefers_fish_abbreviated_workspace_over_center_truncation() {
    assert_eq!(
        workspace_segment_text(
            24,
            Path::new("/home/alice/WorkSpace/merry"),
            "gpt-5.6-sol xhigh"
        ),
        "~/W/merry"
    );
}

#[test]
fn wide_header_keeps_the_full_workspace_path() {
    assert_eq!(
        workspace_segment_text(
            80,
            Path::new("/home/alice/WorkSpace/merry"),
            "gpt-5.6-sol xhigh"
        ),
        "/home/alice/WorkSpace/merry"
    );
}

#[test]
fn very_narrow_header_center_truncates_the_abbreviated_workspace() {
    assert_eq!(
        workspace_segment_text(20, Path::new("/home/alice/services/api-gateway"), "m"),
        "~/s/ap…ateway"
    );
}
