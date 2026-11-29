//! The fleet console's text (`viola console`): the board's rows in the board's own words, then a
//! console-only `LAST` cell, plain ASCII with no SGR, every cell row-escaped.

use chrono::{DateTime, Utc};
use viola_state::board::{Board, GoneInstance};

use super::board::{
    CAPTIONS, EMPTY_BOARD, ForestRow, NOT_APPLICABLE, UNWRAPPED_SEPARATOR, board_line, cut,
    forest_rows,
};
use super::escape::escape_row;

/// The console's seventh caption, after the board's six.
pub(crate) const LAST_CAPTION: &str = "LAST";

/// What a wrapped or gone row with no logged time shows in `LAST`.
const UNKNOWN: &str = "unknown";

/// What a gone row shows in LIVE: the one word that tells it from a live row.
pub(crate) const GONE: &str = "gone";

/// One line of the fleet's text, whether it is an instance's row (the caption, the empty-board
/// line and the separator are not), and a wrapped row's board item name, the one a selection
/// names it by (never its drawn text).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FleetLine {
    pub(crate) text: String,
    pub(crate) row: bool,
    pub(crate) name: Option<String>,
    /// A wrapped row's pending dialog, its kind word and id, as the board read them; no text.
    pub(crate) dialog: Option<Pending>,
    /// A gone instance's row, the console's alone: named, so selectable, with no dialog.
    pub(crate) gone: bool,
}

/// A pending dialog as the console answers it: the snapshot's kind word and its id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Pending {
    pub(crate) kind: String,
    pub(crate) id: u64,
}

/// The selected row's gutter.
pub(crate) const SELECTED_GUTTER: &str = "> ";

/// Every other body line's gutter.
pub(crate) const GUTTER: &str = "  ";

/// `text` behind its gutter: `> ` on the selected row, two spaces on every other.
pub(crate) fn gutter(text: &str, selected: bool) -> String {
    let mark = if selected { SELECTED_GUTTER } else { GUTTER };
    format!("{mark}{text}")
}

/// The age from `at` to `now` in one unit, whole and floored: `12s` under a minute, `4m` under an
/// hour, `2h` under a day, else `3d`; a time ahead of `now` reads `0s`.
pub(crate) fn age_cell(at: DateTime<Utc>, now: DateTime<Utc>) -> String {
    let secs = (now - at).num_seconds().max(0);
    match secs {
        0..60 => format!("{secs}s"),
        60..3_600 => format!("{}m", secs / 60),
        3_600..86_400 => format!("{}h", secs / 3_600),
        _ => format!("{}d", secs / 86_400),
    }
}

fn last_cell(row: &ForestRow<'_>, now: DateTime<Utc>) -> String {
    if !row.item.wrapped {
        return NOT_APPLICABLE.to_owned();
    }
    row.item
        .last_activity
        .map_or_else(|| UNKNOWN.to_owned(), |at| age_cell(at, now))
}

fn width(text: &str) -> usize {
    text.chars().count()
}

/// A gone instance's cells: its name, `gone`, `n/a` in STATUS, WHEEL and DIALOG, its recorded
/// CLI version or `n/a`, and the age of its newest log line or `unknown`.
fn gone_cells(gone: &GoneInstance, now: DateTime<Utc>) -> [String; 7] {
    let last = gone
        .last_activity
        .map_or_else(|| UNKNOWN.to_owned(), |at| age_cell(at, now));
    [
        gone.name.as_ref(),
        GONE,
        NOT_APPLICABLE,
        NOT_APPLICABLE,
        NOT_APPLICABLE,
        gone.cli_version.as_deref().unwrap_or(NOT_APPLICABLE),
        &last,
    ]
    .map(escape_row)
}

/// The fleet's lines as of `now`: the caption row (the board's six captions then `LAST`), the
/// wrapped rows in the board's forest order with the NAME indent, or the board's empty-board line
/// when there is none, then one row per `gone` instance, by name, its NAME unindented, then, when
/// the board holds any, the unwrapped separator and the unwrapped rows. NAME is padded as the
/// board pads it and CLI to its widest cell, so `LAST` starts in one column; every cell is
/// row-escaped.
pub(crate) fn fleet_lines(
    board: &Board,
    gone: &[GoneInstance],
    now: DateTime<Utc>,
) -> Vec<FleetLine> {
    let rows = forest_rows(&board.items);
    let cells: Vec<[String; 7]> = rows
        .iter()
        .map(|row| {
            let [name, live, status, wheel, dialog, cli] = &row.cells;
            [name, live, status, wheel, dialog, cli, &last_cell(row, now)].map(|c| escape_row(c))
        })
        .collect();
    let mut gone: Vec<&GoneInstance> = gone.iter().collect();
    gone.sort_by(|a, b| AsRef::<str>::as_ref(&a.name).cmp(b.name.as_ref()));
    let gone_cells: Vec<[String; 7]> = gone.iter().map(|g| gone_cells(g, now)).collect();
    let column = rows
        .iter()
        .zip(&cells)
        .map(|(row, cells)| row.indent + width(&cells[0]))
        .chain(gone_cells.iter().map(|cells| width(&cells[0])))
        .fold(width(CAPTIONS[0]), usize::max);
    let cli_column = cells
        .iter()
        .chain(&gone_cells)
        .map(|cells| width(&cells[5]))
        .fold(width(CAPTIONS[5]), usize::max);
    let line = |indent: usize, cells: [&str; 7]| {
        let [name, live, status, wheel, dialog, cli, last] = cells;
        let pad = " ".repeat(cli_column - width(cli));
        format!(
            "{}{pad}  {last}",
            board_line(
                column,
                indent,
                [name, live, status, wheel, dialog, cli],
                None
            )
        )
    };
    let [name, live, status, wheel, dialog, cli] = CAPTIONS;
    let mut lines = vec![FleetLine {
        text: line(0, [name, live, status, wheel, dialog, cli, LAST_CAPTION]),
        row: false,
        name: None,
        dialog: None,
        gone: false,
    }];
    let wrapped = rows.iter().filter(|row| row.item.wrapped).count();
    let drawn = rows.iter().zip(&cells).map(|(row, cells)| FleetLine {
        text: line(row.indent, cells.each_ref().map(String::as_str)),
        row: true,
        name: row.item.wrapped.then(|| row.item.name.clone()),
        dialog: match (row.item.wrapped, &row.item.dialog_kind, row.item.dialog_id) {
            (true, Some(kind), Some(id)) => Some(Pending {
                kind: kind.clone(),
                id,
            }),
            _ => None,
        },
        gone: false,
    });
    let mut drawn = drawn.collect::<Vec<_>>().into_iter();
    lines.extend(drawn.by_ref().take(wrapped));
    if wrapped == 0 {
        lines.push(FleetLine {
            text: EMPTY_BOARD.to_owned(),
            row: false,
            name: None,
            dialog: None,
            gone: false,
        });
    }
    lines.extend(gone.iter().zip(&gone_cells).map(|(g, cells)| FleetLine {
        text: line(0, cells.each_ref().map(String::as_str)),
        row: true,
        name: Some(g.name.as_ref().to_owned()),
        dialog: None,
        gone: true,
    }));
    if wrapped < rows.len() {
        lines.push(FleetLine {
            text: UNWRAPPED_SEPARATOR.to_owned(),
            row: false,
            name: None,
            dialog: None,
            gone: false,
        });
        lines.extend(drawn);
    }
    lines
}

/// `line` cut to `columns` characters ending in `...` (`columns` − 3 kept), never inside a `\xHH`
/// escape; a line of `columns` or fewer is left whole.
pub(crate) fn cut_line(line: &str, columns: usize) -> String {
    if width(line) <= columns {
        return line.to_owned();
    }
    cut(line, columns)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone as _;
    use rstest::rstest;
    use viola_state::board::{Item, JoinKeys, RowLiveness, SessionStatus, SkippedTotal};
    use viola_state::snapshot::Wheel;

    fn now() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 11, 28, 12, 0, 0)
            .single()
            .expect("valid date")
    }

    fn item(name: &str) -> Item {
        Item {
            name: name.to_owned(),
            wrapped: true,
            liveness: RowLiveness::Live,
            status: SessionStatus::Unknown,
            wheel: Some(Wheel::Driver),
            dialog_pending: false,
            cli_version: Some("2.1.332".to_owned()),
            cli_verified: Some(true),
            parent: None,
            role: None,
            model: None,
            effort: None,
            window: None,
            origin: None,
            dialog_kind: None,
            dialog_id: None,
            join: JoinKeys::default(),
            last_activity: Some(now() - chrono::Duration::seconds(12)),
        }
    }

    fn unwrapped(name: &str) -> Item {
        Item {
            wrapped: false,
            wheel: None,
            cli_version: None,
            cli_verified: None,
            last_activity: None,
            ..item(name)
        }
    }

    fn board(items: Vec<Item>) -> Board {
        Board {
            items,
            links: Vec::new(),
            skipped: SkippedTotal::default(),
        }
    }

    fn texts(board: &Board) -> Vec<String> {
        fleet_lines(board, &[], now())
            .into_iter()
            .map(|line| line.text)
            .collect()
    }

    #[test]
    fn fleet_caption_row_is_the_six_captions_then_last() {
        let lines = texts(&board(vec![item("builder")]));
        assert_eq!(
            lines,
            [
                "NAME     LIVE   STATUS   WHEEL                    DIALOG             CLI               LAST",
                "builder  live   unknown  driver                   none               2.1.332 verified  12s",
            ]
        );
    }

    #[test]
    fn fleet_rows_keep_the_forest_order_and_indent() {
        let mut child = item("builder");
        child.parent = Some("overseer".to_owned());
        let mut grandchild = item("aworker");
        grandchild.parent = Some("builder".to_owned());
        let lines = fleet_lines(
            &board(vec![grandchild, child, item("overseer"), unwrapped("s-1")]),
            &[],
            now(),
        );
        let names: Vec<(&str, bool)> = lines
            .iter()
            .map(|line| {
                let end = line.text.find("  live").unwrap_or(line.text.len());
                (line.text[..end].trim_end(), line.row)
            })
            .collect();
        assert_eq!(
            names,
            [
                (
                    "NAME         LIVE   STATUS   WHEEL                    DIALOG             CLI               LAST",
                    false
                ),
                ("overseer", true),
                ("  builder", true),
                ("    aworker", true),
                ("-- UNWRAPPED - READ-ONLY --", false),
                ("s-1", true),
            ]
        );
    }

    #[rstest]
    #[case::seconds(Some(12), true, "12s")]
    #[case::minutes(Some(4 * 60 + 59), true, "4m")]
    #[case::hours(Some(2 * 3_600 + 59), true, "2h")]
    #[case::days(Some(3 * 86_400 + 5), true, "3d")]
    #[case::ahead(Some(-30), true, "0s")]
    #[case::none(None, true, "unknown")]
    #[case::unwrapped(Some(12), false, "n/a")]
    fn fleet_last_cell_reads_the_age_in_one_unit(
        #[case] seconds_ago: Option<i64>,
        #[case] wrapped: bool,
        #[case] cell: &str,
    ) {
        let mut row = item("builder");
        row.wrapped = wrapped;
        row.last_activity = seconds_ago.map(|s| now() - chrono::Duration::seconds(s));
        let lines = texts(&board(vec![row]));
        let drawn = lines
            .iter()
            .find(|line| line.starts_with("builder"))
            .expect("the row");
        assert!(drawn.ends_with(&format!("  {cell}")), "{drawn}");
    }

    #[test]
    fn fleet_cells_escape_every_control_character() {
        let mut wrapped = item("builder");
        wrapped.cli_version = Some("2.1\u{1b}[2J\u{9b}\u{7f}\n\t".to_owned());
        let lines = texts(&board(vec![wrapped, unwrapped("s\u{1b}]0;x\u{7}\u{85}")]));
        for line in &lines {
            assert!(!line.chars().any(char::is_control), "{line:?}");
        }
        assert!(lines[1].contains("2.1\\x1B[2J\\x9B\\x7F\\x0A\\x09 verified"));
        assert!(
            lines[3].starts_with("s\\x1B]0;x\\x07\\x85"),
            "{:?}",
            lines[3]
        );
    }

    #[test]
    fn fleet_state_words_are_the_boards() {
        let mut stale = item("aaa");
        stale.liveness = RowLiveness::Stale;
        let mut question = item("bbb");
        question.dialog_pending = true;
        question.dialog_kind = Some("question".to_owned());
        let mut busy = item("ccc");
        busy.status = SessionStatus::Busy;
        let mut human = item("ddd");
        human.wheel = Some(Wheel::Human);
        let mut unverified = item("eee");
        unverified.cli_verified = Some(false);
        let lines = texts(&board(vec![stale, question, busy, human, unverified]));
        assert_eq!(
            lines[1..],
            [
                "aaa   stale  unknown  driver                   none               2.1.332 verified        12s",
                "bbb   live   unknown  driver                   DIALOG question    2.1.332 verified        12s",
                "ccc   live   busy     driver                   none               2.1.332 verified        12s",
                "ddd   live   unknown  human                    none               2.1.332 verified        12s",
                "eee   live   unknown  driver                   none               2.1.332 unverified-cli  12s",
            ]
        );
    }

    #[test]
    fn fleet_empty_board_draws_the_empty_line() {
        let lines = fleet_lines(&board(Vec::new()), &[], now());
        assert_eq!(
            lines,
            [
                FleetLine {
                    text: "NAME  LIVE   STATUS   WHEEL                    DIALOG             CLI  LAST"
                        .to_owned(),
                    row: false,
                    name: None,
                    dialog: None,
                    gone: false,
                },
                FleetLine {
                    text: "no wrapped sessions  start one: viola run <name> -- claude".to_owned(),
                    row: false,
                    name: None,
                    dialog: None,
                    gone: false,
                },
            ]
        );
    }

    #[test]
    fn fleet_rows_name_only_wrapped_items() {
        let lines = fleet_lines(&board(vec![item("builder"), unwrapped("s-1")]), &[], now());
        let names: Vec<Option<&str>> = lines.iter().map(|l| l.name.as_deref()).collect();
        assert_eq!(names, [None, Some("builder"), None, None]);
    }

    fn gone(name: &str, cli: Option<&str>, seconds_ago: Option<i64>) -> GoneInstance {
        GoneInstance {
            name: viola_core::ViolaName::try_new(name.to_owned()).expect("name"),
            dir: std::path::PathBuf::from("/h/instances").join(name),
            beat_before: true,
            exited: false,
            last_activity: seconds_ago.map(|s| now() - chrono::Duration::seconds(s)),
            cli_version: cli.map(str::to_owned),
            parent: None,
            cwd: None,
        }
    }

    #[test]
    fn fleet_gone_rows_follow_the_wrapped_rows_with_gone_in_live() {
        let gone = [
            gone("zed", None, None),
            gone("alpha", Some("2.1.330"), Some(300)),
        ];
        let lines = fleet_lines(
            &board(vec![item("builder"), unwrapped("s-1")]),
            &gone,
            now(),
        );
        let drawn: Vec<(&str, bool, Option<&str>, bool)> = lines
            .iter()
            .map(|l| (l.text.as_str(), l.row, l.name.as_deref(), l.gone))
            .collect();
        assert_eq!(
            drawn,
            [
                (
                    "NAME     LIVE   STATUS   WHEEL                    DIALOG             CLI               LAST",
                    false,
                    None,
                    false
                ),
                (
                    "builder  live   unknown  driver                   none               2.1.332 verified  12s",
                    true,
                    Some("builder"),
                    false
                ),
                (
                    "alpha    gone   n/a      n/a                      n/a                2.1.330           5m",
                    true,
                    Some("alpha"),
                    true
                ),
                (
                    "zed      gone   n/a      n/a                      n/a                n/a               unknown",
                    true,
                    Some("zed"),
                    true
                ),
                ("-- UNWRAPPED - READ-ONLY --", false, None, false),
                (
                    "s-1      live   unknown  n/a                      n/a                n/a               n/a",
                    true,
                    None,
                    false
                ),
            ]
        );
        for line in &lines {
            assert!(!line.text.contains('\u{1b}'), "no SGR: {:?}", line.text);
        }
    }

    #[test]
    fn fleet_gutter_marks_the_selected_row_alone() {
        assert_eq!(gutter("builder", true), "> builder");
        assert_eq!(gutter("builder", false), "  builder");
    }

    #[rstest]
    #[case::past_the_width("abcdefghij", 8, "abcde...")]
    #[case::at_the_width("abcdefgh", 8, "abcdefgh")]
    #[case::under_it("abc", 8, "abc")]
    fn fleet_cut_past_the_width_ends_in_dots(
        #[case] line: &str,
        #[case] columns: usize,
        #[case] cut: &str,
    ) {
        assert_eq!(cut_line(line, columns), cut);
    }

    #[test]
    fn fleet_cut_past_the_width_of_a_drawn_row_keeps_the_columns() {
        let lines = texts(&board(vec![item("builder")]));
        let cut = cut_line(&lines[1], 80);
        assert_eq!(cut.chars().count(), 80);
        assert!(cut.ends_with("..."));
        assert!(cut.starts_with("builder  live   unknown  driver"));
    }

    #[rstest]
    #[case::inside_the_escape("abcd\\x1Bxyz", 8, "abcd...")]
    #[case::at_its_last_digit("abc\\x1Bxyz", 9, "abc...")]
    #[case::after_it("ab\\x1Bxyzw", 9, "ab\\x1B...")]
    fn fleet_cut_never_splits_an_escape(
        #[case] line: &str,
        #[case] columns: usize,
        #[case] cut: &str,
    ) {
        assert_eq!(cut_line(line, columns), cut);
    }
}
