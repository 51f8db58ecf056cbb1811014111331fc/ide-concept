<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="media/logo-dark.webp">
    <img src="media/logo-light.webp" alt="Twinberry" width="307">
  </picture>
</p>

<p align="center">An agentic IDE that's still comfortable to code in.</p>

<p align="center">
  <img src="https://img.shields.io/badge/status-WIP-1F6FC4" alt="Status: work in progress">
  <img src="https://img.shields.io/badge/type-interactive%20mock-6B7280" alt="Type: interactive mock">
</p>

<p align="center">
  <img src="media/hero.webp" width="100%" alt="Video of the main features">
</p>

Traditional IDEs have agents as extensions. ADEs (agentic development environments) are built around the chat. You can still open and edit files in them, but it's uncomfortable. This prototype explores how to keep the features of an ADE in an IDE that's still comfortable to code in.

## Features

<table>
<tr>
<td width="50%" valign="top">
<h3>Code, chat or split view</h3>
<p>The buttons at the top left change the layout. Your open files and chats stay open when you switch.</p>
<img src="media/layouts.webp" alt="Switching between the three layouts">
</td>
<td width="50%" valign="top">
<h3>Editor</h3>
<p>It has a file tree, tabs and breadcrumbs, and works fine without the agent.</p>
<img src="media/editor.webp" alt="Opening files from the tree and the breadcrumbs">
</td>
</tr>
<tr>
<td width="50%" valign="top">
<h3>Hide the file tree</h3>
<p>One button hides the tree and brings it back. The one next to it folds all folders.</p>
<img src="media/tree.webp" alt="Hiding the file tree and showing it again">
</td>
<td width="50%" valign="top">
<h3>Search</h3>
<p>Searches files, code and chats. The preview is next to the results.</p>
<img src="media/search.webp" alt="Searching for todo">
</td>
</tr>
<tr>
<td width="50%" valign="top">
<h3>Files the agent touched</h3>
<p>The tree marks the files that the agent has read or changed. File names in the chat are links to the code.</p>
<img src="media/touched.webp" alt="Opening a file from the chat">
</td>
<td width="50%" valign="top">
<h3>Multiple chats</h3>
<p>Each chat runs separately, so one can work while you read another. A new chat is named after its first message.</p>
<img src="media/chats.webp" alt="Sending the first message in a new chat">
</td>
</tr>
<tr>
<td width="50%" valign="top">
<h3>Review changes</h3>
<p>Every block in the diff has a Keep and an Undo button.</p>
<img src="media/review.webp" alt="Keeping three blocks of a diff and undoing one">
</td>
<td width="50%" valign="top">
<h3>Go back to a message</h3>
<p>Restores the files to how they were before that message. You can undo this too.</p>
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
<p>A skill is a set of instructions you write once. Type <kbd>/</kbd> in a chat to use it.</p>
<img src="media/skills.webp" alt="Creating a skill and using it in a chat">
</td>
</tr>
<tr>
<td width="50%" valign="top">
<h3>Terminal</h3>
<p>The terminal floats over the window. You can move and resize it.</p>
<img src="media/terminal.webp" alt="Running tests in the terminal">
</td>
<td width="50%" valign="top">
<h3>Commit and push</h3>
<p>The commit menu is in the title bar. You can leave files out of a commit there.</p>
<img src="media/commit.webp" alt="Writing a commit message and pushing">
</td>
</tr>
</table>

---

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="media/logo-dark.webp">
    <img src="media/logo-light.webp" alt="Twinberry" width="245">
  </picture>
</p>

<p align="center">© 2026 Haris Rancevas. Released under <a href="LICENSE">GPL-3.0</a>.</p>
