<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="media/logo-dark.webp">
    <img src="media/logo-light.webp" alt="Bo" width="100">
  </picture>
</p>

<p align="center"><b>Your editor when you want it, your agent when you don't.</b></p>

<p align="center">
  <img src="https://img.shields.io/badge/status-WIP-1F6FC4" alt="Status: work in progress">
  <img src="https://img.shields.io/badge/type-interactive%20mock-6B7280" alt="Type: interactive mock">
</p>

<p align="center">
  <picture><source media="(prefers-color-scheme: dark)" srcset="media/status-dark.svg"><img src="media/status-light.svg" alt="In development. Watch the repository to follow along"></picture>
</p>

<p align="center">
  <img src="media/hero.webp" width="100%" alt="Video of the main features">
</p>

Some days you write the code yourself, other days you leave it to an agent. IDEs are made for the first and ADEs for the second, so you end up switching apps. In Bo you switch layouts, and when you hand over a task, it goes to a model that fits the job or one you pick.

## Agent states

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="media/faces-dark.webp">
    <img src="media/faces-light.webp" width="100%" alt="The agent's face in each chat state: new chat, starting, working, needs your OK, done, stopped, limit reached, reconnecting and model unavailable">
  </picture>
</p>

## Features

<table>
<tr>
<td width="50%" valign="top">
<h3>Choose how you work</h3>
<p>Switch between code (<kbd>⌘1</kbd>), code and chat (<kbd>⌘2</kbd>) and chat (<kbd>⌘3</kbd>).</p>
<img src="media/work.webp" alt="Switching between the three layouts">
</td>
<td width="50%" valign="top">
<h3>Automatic model choice</h3>
<p>The model, reasoning and agent are on Auto by default. You can change them in the session settings.</p>
<img src="media/auto.webp" alt="Sending a message and opening the session settings">
</td>
</tr>
<tr>
<td width="50%" valign="top">
<h3>Editor</h3>
<p>It has a file tree, tabs and breadcrumbs. The tree can be hidden with one button.</p>
<img src="media/editor.webp" alt="Opening files and hiding the file tree">
</td>
<td width="50%" valign="top">
<h3>Search</h3>
<p>Searches files, code and chats, with a preview next to the results.</p>
<img src="media/search.webp" alt="Searching for toggle">
</td>
</tr>
<tr>
<td width="50%" valign="top">
<h3>Files the agent touched</h3>
<p>The file tree marks the files that the agent has read or changed. File names in the chat are links to the code.</p>
<img src="media/touched.webp" alt="Opening a file from the chat">
</td>
<td width="50%" valign="top">
<h3>Multiple chats</h3>
<p>Every chat runs separately, so one can work while you read another.</p>
<img src="media/chats.webp" alt="Sending the first message in a new chat">
</td>
</tr>
<tr>
<td width="50%" valign="top">
<h3>Review changes</h3>
<p>Every block in the diff has a Keep and an Undo button.</p>
<img src="media/review.webp" alt="Keeping three blocks of a diff">
</td>
<td width="50%" valign="top">
<h3>Go back to a message</h3>
<p>This puts the files back to how they were before that message. It can be undone.</p>
<img src="media/restore.webp" alt="Restoring files from the chat">
</td>
</tr>
<tr>
<td width="50%" valign="top">
<h3>Custom agents</h3>
<p>You write the instructions and choose which skills the agent gets.</p>
<img src="media/agents.webp" alt="Creating an agent called docs-writer">
</td>
<td width="50%" valign="top">
<h3>Skills</h3>
<p>A skill is a set of instructions that you write once and use by typing <kbd>/</kbd> in a chat.</p>
<img src="media/skills.webp" alt="Using a skill in a chat">
</td>
</tr>
<tr>
<td width="50%" valign="top">
<h3>Terminal</h3>
<p>The terminal is a floating window that you can move and resize.</p>
<img src="media/terminal.webp" alt="Running tests in the terminal">
</td>
<td width="50%" valign="top">
<h3>Commit and push</h3>
<p>You can commit from the chat when the agent is done, or from the title bar.</p>
<img src="media/commit.webp" alt="Writing a commit message and pushing">
</td>
</tr>
</table>

---

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="media/footer-dark.svg">
    <img src="media/footer-light.svg" alt="Keep an eye on this one" width="300">
  </picture>
</p>

<p align="center"><a href="https://discord.gg/2agv2m55T"><picture><source media="(prefers-color-scheme: dark)" srcset="media/discord-dark.svg"><img src="media/discord-light.svg" alt="Join us on Discord"></picture></a><a href="LICENSE"><picture><source media="(prefers-color-scheme: dark)" srcset="media/license-dark.svg"><img src="media/license-light.svg" alt="GPL-3.0 license"></picture></a></p>

<p align="center">The bundled tools keep <a href="licenses/README.md">their own licenses</a>.</p>
