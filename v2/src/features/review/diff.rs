type Row = (Option<u32>, Option<u32>, &'static str);

const DIFF: [Row; 22] = [
    (Some(1), Some(1), "import { load, save } from './storage'"),
    (Some(2), Some(2), ""),
    (Some(3), None, "export interface Todo { text: string }"),
    (None, Some(3), "export interface Todo { text: string; done: boolean }"),
    (Some(4), Some(4), ""),
    (Some(5), Some(5), "export const todos: Todo[] = load()"),
    (Some(6), Some(6), ""),
    (Some(7), Some(7), "export function add(text: string) {"),
    (Some(8), None, "  todos.push({ text })"),
    (None, Some(8), "  todos.push({ text, done: false })"),
    (Some(9), Some(9), "  save(todos)"),
    (Some(10), Some(10), "}"),
    (Some(11), Some(11), ""),
    (None, Some(12), "export function toggle(todo: Todo) {"),
    (None, Some(13), "  todo.done = !todo.done"),
    (None, Some(14), "  save(todos)"),
    (None, Some(15), "}"),
    (None, Some(16), ""),
    (Some(12), Some(17), "export function left() {"),
    (Some(13), None, "  return todos.length"),
    (None, Some(18), "  return todos.filter((todo) => !todo.done).length"),
    (Some(14), Some(19), "}"),
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Side {
    Same,
    Added,
    Removed,
}

#[derive(Clone, Copy)]
pub struct DiffLine {
    pub old: Option<u32>,
    pub new: Option<u32>,
    pub code: &'static str,
}

impl DiffLine {
    pub fn side(&self) -> Side {
        match (self.old, self.new) {
            (Some(_), Some(_)) => Side::Same,
            (Some(_), None) => Side::Removed,
            _ => Side::Added,
        }
    }

    fn is_changed(&self) -> bool {
        self.side() != Side::Same
    }
}

pub struct Hunk {
    pub id: usize,
    pub is_changed: bool,
    pub lines: Vec<DiffLine>,
}

pub fn hunks(hides_whitespace: bool) -> Vec<Hunk> {
    let mut hunks: Vec<Hunk> = vec![];

    for (old, new, code) in DIFF {
        let line = DiffLine { old, new, code };
        let is_changed = line.is_changed();

        if hides_whitespace && is_changed && code.trim().is_empty() {
            continue;
        }

        match hunks.last_mut() {
            Some(last) if last.is_changed == is_changed => last.lines.push(line),
            _ => hunks.push(Hunk { id: hunks.len(), is_changed, lines: vec![line] }),
        }
    }

    hunks
}

pub fn side_by_side(lines: &[DiffLine]) -> Vec<(Option<DiffLine>, Option<DiffLine>)> {
    let on = |side| lines.iter().filter(move |line| line.side() == side).copied();
    let removed: Vec<_> = on(Side::Removed).collect();
    let added: Vec<_> = on(Side::Added).collect();

    if removed.is_empty() && added.is_empty() {
        return lines.iter().map(|line| (Some(*line), Some(*line))).collect();
    }

    (0..removed.len().max(added.len()))
        .map(|row| (removed.get(row).copied(), added.get(row).copied()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_changes_into_hunks() {
        let changed: Vec<usize> = hunks(false)
            .iter()
            .filter(|hunk| hunk.is_changed)
            .map(|hunk| hunk.lines.len())
            .collect();

        assert_eq!(changed, [2, 2, 5, 2]);
        assert_eq!(hunks(true).iter().map(|hunk| hunk.lines.len()).sum::<usize>(), DIFF.len() - 1);
    }

    #[test]
    fn pairs_removed_and_added_lines() {
        let all = hunks(false);
        let toggle = side_by_side(&all[5].lines);

        assert_eq!(toggle.len(), 5);
        assert!(toggle.iter().all(|(left, right)| left.is_none() && right.is_some()));
        assert!(
            side_by_side(&all[1].lines)
                .iter()
                .all(|(left, right)| left.is_some() && right.is_some())
        );
    }
}
