pub const PROJECT: &str = "todo-app";

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Change {
    None,
    Added,
    Modified,
    Current,
}

use Change::{Added, Current, Modified, None};

pub type Line = (&'static str, Change);

pub const FILES: [(&str, &[Line]); 8] = [
    (
        "src/todos.ts",
        &[
            ("import { load, save } from './storage'", None),
            ("", None),
            ("export interface Todo { text: string; done: boolean }", Modified),
            ("", None),
            ("export const todos: Todo[] = load()", None),
            ("", None),
            ("export function add(text: string) {", None),
            ("  todos.push({ text, done: false })", Modified),
            ("  save(todos)", None),
            ("}", None),
            ("", None),
            ("export function toggle(todo: Todo) {", Added),
            ("  todo.done = !todo.done", Current),
            ("  save(todos)", Added),
            ("}", Added),
            ("", Added),
            ("export function left() {", None),
            ("  return todos.filter((todo) => !todo.done).length", Modified),
            ("}", None),
        ],
    ),
    (
        "src/storage.ts",
        &[
            ("import type { Todo } from './todos'", None),
            ("", None),
            ("const KEY = 'todos'", None),
            ("", None),
            ("export function load(): Todo[] {", None),
            ("  return JSON.parse(localStorage.getItem(KEY) ?? '[]')", None),
            ("}", None),
            ("", None),
            ("export function save(todos: Todo[]) {", None),
            ("  localStorage.setItem(KEY, JSON.stringify(todos))", None),
            ("}", None),
        ],
    ),
    (
        "src/main.ts",
        &[
            ("import { list } from './ui/list'", None),
            ("", None),
            ("document.body.append(list())", None),
        ],
    ),
    (
        "src/ui/item.ts",
        &[
            ("import { toggle, type Todo } from '../todos'", Modified),
            ("", None),
            ("export function item(todo: Todo) {", None),
            ("  const li = document.createElement('li')", None),
            ("  li.textContent = todo.text", None),
            ("  li.className = todo.done ? 'done' : ''", Added),
            ("  li.onclick = () => toggle(todo)", Added),
            ("  return li", None),
            ("}", None),
        ],
    ),
    (
        "src/ui/list.ts",
        &[
            ("import { todos } from '../todos'", None),
            ("import { item } from './item'", None),
            ("", None),
            ("export function list() {", None),
            ("  const ul = document.createElement('ul')", None),
            ("  ul.append(...todos.map(item))", None),
            ("  return ul", None),
            ("}", None),
        ],
    ),
    (
        "test/todos.test.ts",
        &[
            ("import { expect, it } from 'vitest'", Added),
            ("import { add, left, todos, toggle } from '../src/todos'", Added),
            ("", Added),
            ("it('marks a todo as done', () => {", Added),
            ("  add('Buy milk')", Added),
            ("  toggle(todos[0])", Added),
            ("  expect(left()).toBe(0)", Added),
            ("})", Added),
        ],
    ),
    (
        "package.json",
        &[
            ("{", None),
            ("  \"name\": \"todo-app\",", None),
            ("  \"scripts\": {", None),
            ("    \"dev\": \"vite\",", None),
            ("    \"test\": \"vitest run\"", None),
            ("  }", None),
            ("}", None),
        ],
    ),
    (
        "README.md",
        &[("# todo-app", None), ("", None), ("A small todo list. Run `npm run dev`.", None)],
    ),
];

pub fn lines_of(path: &str) -> &'static [Line] {
    FILES.iter().find(|(file, _)| *file == path).map_or(&[], |(_, lines)| lines)
}
