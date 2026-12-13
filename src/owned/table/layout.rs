//! A browser's auto table layout, over the grid a table is: its `auto`
//! columns share the room they have by their min- and max-content widths, as
//! CSS's auto table layout shares a table's width among its columns, where a
//! grid's `auto` tracks share what is left evenly.

use taffy::NodeId;

use crate::Track;
use crate::layout_tree::LayoutTree;

/// A table under the root being solved, and its columns' tracks.
struct Table {
    node: NodeId,
    tracks: Box<[Track]>,
}

impl Table {
    /// The widths of the table's `auto` columns from the last solve, or
    /// `None` if the grid did not lay out its columns.
    fn auto_widths(&self, tree: &LayoutTree) -> Option<Vec<f32>> {
        let widths = tree.column_widths(self.node);
        (widths.len() == self.tracks.len()).then(|| {
            self.tracks
                .iter()
                .zip(widths)
                .filter(|(track, _)| track.is_auto())
                .map(|(_, width)| width)
                .collect()
        })
    }

    /// Gives the table's `auto` columns the tracks `auto` makes of each in
    /// turn; its other columns keep theirs.
    fn set_auto(&self, tree: &mut LayoutTree, mut auto: impl FnMut() -> Track) {
        let tracks: Vec<Track> = self
            .tracks
            .iter()
            .map(|track| if track.is_auto() { auto() } else { *track })
            .collect();
        let mut style = tree.style(self.node).clone();
        style.grid_template_columns = crate::tw::grid_template(&tracks);
        tree.set_style(self.node, style);
    }
}

/// How wide a column's content can be laid out: its narrowest, the widest
/// its cells' minimum sizes allow, and its widest, with no line wrapped.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Content {
    min: f32,
    max: f32,
}

/// Lays out the tree under `root` with `compute`, its tables' `auto` columns
/// sized as a browser sizes a table's: the room the grid gave them is shared
/// by their content widths, measured by solving again with each column at its
/// max-content width and, if they do not all fit, with the table squeezed.
pub(crate) fn solve(tree: &mut LayoutTree, root: NodeId, mut compute: impl FnMut(&mut LayoutTree)) {
    let tables = tables(tree, root);
    for table in &tables {
        table.set_auto(tree, Track::auto);
    }
    compute(tree);
    let rooms: Vec<Option<f32>> = tables
        .iter()
        .map(|table| Some(table.auto_widths(tree)?.iter().sum()))
        .collect();
    if rooms.iter().all(Option::is_none) {
        return;
    }
    let maxes = measure(tree, &tables, &mut compute, |tree, table| {
        table.set_auto(tree, Track::max_content);
    });
    let fits = rooms
        .iter()
        .zip(&maxes)
        .all(|(room, max)| match (room, max) {
            (Some(room), Some(max)) => *room >= max.iter().sum::<f32>(),
            _ => true,
        });
    let mins = match fits {
        true => maxes.clone(),
        false => {
            let styles: Vec<taffy::Style> = tables
                .iter()
                .map(|table| tree.style(table.node).clone())
                .collect();
            let mins = measure(tree, &tables, &mut compute, squeeze);
            for (table, style) in tables.iter().zip(styles) {
                tree.set_style(table.node, style);
            }
            mins
        }
    };
    for ((table, room), (min, max)) in tables.iter().zip(rooms).zip(mins.into_iter().zip(maxes)) {
        let (Some(room), Some(min), Some(max)) = (room, min, max) else {
            table.set_auto(tree, Track::auto);
            continue;
        };
        let columns: Vec<Content> = min
            .into_iter()
            .zip(max)
            .map(|(min, max)| Content {
                min,
                max: max.max(min),
            })
            .collect();
        let mut widths = share(room, &columns).into_iter();
        table.set_auto(tree, || {
            Track::minmax(Track::auto(), Track::px(widths.next().unwrap_or(0.0)))
        });
    }
    compute(tree);
}

/// The widths of each table's `auto` columns, solved with each table
/// changed by `edit`.
fn measure(
    tree: &mut LayoutTree,
    tables: &[Table],
    compute: &mut impl FnMut(&mut LayoutTree),
    edit: impl Fn(&mut LayoutTree, &Table),
) -> Vec<Option<Vec<f32>>> {
    for table in tables {
        edit(tree, table);
    }
    compute(tree);
    tables.iter().map(|table| table.auto_widths(tree)).collect()
}

/// Squeezes the table to no width, its `auto` columns `auto` again, so that
/// each is at its minimum: the width a track's maximum does not cap, which
/// a fixed one would.
fn squeeze(tree: &mut LayoutTree, table: &Table) {
    table.set_auto(tree, Track::auto);
    let mut style = tree.style(table.node).clone();
    style.size.width = taffy::Dimension::length(0.0);
    style.min_size.width = taffy::LengthPercentageAuto::length(0.0);
    tree.set_style(table.node, style);
}

/// The tables under `root` with `auto` columns that no flexible track takes
/// the room from, outside its scroll containers' content, which is solved on
/// its own.
fn tables(tree: &LayoutTree, root: NodeId) -> Vec<Table> {
    let mut found = Vec::new();
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        if let Some(tracks) = tree.node(node).and_then(|context| context.table.as_ref())
            && tracks.iter().any(Track::is_auto)
            && !tracks.iter().any(Track::is_flexible)
        {
            found.push(Table {
                node,
                tracks: tracks.clone(),
            });
        }
        stack.extend(tree.children(node));
    }
    found
}

/// CSS's auto table layout of columns of `columns`' content in `room`: each
/// column at least its minimum; then, up to the room, each grown from its
/// minimum toward its max-content width by the same fraction of the
/// difference; and any room left over shared in proportion to max-content
/// widths, or evenly if every column is empty.
fn share(room: f32, columns: &[Content]) -> Vec<f32> {
    let min: f32 = columns.iter().map(|column| column.min).sum();
    let max: f32 = columns.iter().map(|column| column.max).sum();
    if room >= max {
        if max > 0.0 {
            columns
                .iter()
                .map(|column| column.max * room / max)
                .collect()
        } else {
            let even = room / columns.len().max(1) as f32;
            vec![even; columns.len()]
        }
    } else if room <= min {
        columns.iter().map(|column| column.min).collect()
    } else {
        let grown = (room - min) / (max - min);
        columns
            .iter()
            .map(|column| column.min + (column.max - column.min) * grown)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_widths(got: &[f32], want: &[f32]) {
        assert_eq!(got.len(), want.len(), "{got:?} for {want:?}");
        for (got, want) in got.iter().zip(want) {
            assert!((got - want).abs() < 0.05, "{got:?} for {want:?}");
        }
    }

    /// Chrome's widths for one row of three cells of 16 px sans-serif,
    /// "alpha beta gamma delta", "x" and "longwordhere short", unpadded.
    fn chrome_columns() -> [Content; 3] {
        [
            Content {
                min: 53.344,
                max: 171.672,
            },
            Content { min: 8.0, max: 8.0 },
            Content {
                min: 96.953,
                max: 136.969,
            },
        ]
    }

    #[test]
    fn room_past_the_max_content_widths_is_shared_in_their_proportion() {
        assert_widths(
            &share(400.0, &chrome_columns()),
            &[216.859, 10.094, 173.047],
        );
    }

    #[test]
    fn short_of_them_each_column_grows_from_its_minimum_by_one_fraction() {
        assert_widths(&share(200.0, &chrome_columns()), &[84.5, 8.0, 107.5]);
        assert_widths(&share(250.0, &chrome_columns()), &[121.859, 8.0, 120.141]);
    }

    #[test]
    fn short_of_the_minimums_each_column_keeps_its_own() {
        assert_widths(&share(150.0, &chrome_columns()), &[53.344, 8.0, 96.953]);
    }

    #[test]
    fn empty_columns_share_the_room_evenly() {
        let empty = Content { min: 0.0, max: 0.0 };
        assert_widths(&share(90.0, &[empty; 3]), &[30.0; 3]);
    }
}
