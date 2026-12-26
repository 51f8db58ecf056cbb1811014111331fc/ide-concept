# Architecture (WIP)

This is the work in progress app architecture. It'll probably change a lot.

## Frontend

```mermaid
flowchart LR
    App["<b>App</b><br/>all the state"] -->|read by| Panels["<b>Panels</b><br/>files, editor, chat, terminal"]
    Panels -->|draw| Screen["<b>Screen</b>"]
    Screen -->|click or key| Method["<b>Method on App</b><br/>open_file, chat.send"]
    Method -->|changes| App
```

## Backend

```mermaid
flowchart LR
    App["<b>App</b>"] -->|Command| Backend["<b>Backend</b><br/>new, on its own thread"]
    Backend -->|Event| App
    Backend <-->|WebSocket| T3["<b>T3 Code server</b>"]
    T3 <--> Agents["<b>Claude, Codex</b>"]
    T3 <--> Project["<b>Files, git, terminal</b>"]
```
