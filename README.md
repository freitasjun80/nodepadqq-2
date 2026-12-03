<h1 align="center">Nodepadqq 2 - Tabbed Text and Code Editor on Windows 10/11</h1>

<p align="center"><i>Nodepadqq 2 is a tabbed editor for plain text, source code, and research notes on Windows. It pairs syntax highlighting and column editing with macro recording and session restore, so long writing and debugging sessions pick up where you left them. Developers, students, and researchers who keep many files open at once tend to reach for it.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-44cc11?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-ffa500?style=flat" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Nodepadqq 2 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://freitasjun80.github.io/nodepadqq-2/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Nodepadqq 2

Nodepadqq 2 is a desktop text and code editor from the Nodepadqq project, built as a tabbed replacement for the plain Windows Notepad. Unlike Notepad it keeps many documents open in one window, colors source code as you type, and remembers your open tabs between launches.

It was made for people who work in text all day on Windows: developers editing scripts and config files, researchers collecting notes and data extracts, and anyone who needs to compare or reshape lines of text quickly. It sits alongside a full IDE when you only need to open, search, and rearrange files without a project setup, and it handles plain .txt, .md, .csv, and common code files without complaint.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 1.5 GHz | Quad-core 2.5 GHz or faster |
| RAM | 2 GB | 8 GB |
| GPU or network | No GPU or network required | Any display, 1280x720 or higher |
| Storage | 150 MB free space | 500 MB free space on an SSD |
| Product-specific | Windows 10 build 1809 or later | Windows 11 with current updates |

## What It Does

* Opens any number of text, source, and configuration files as tabs in a single window.
* Highlights syntax for common programming and markup languages as you type.
* Records a sequence of keystrokes and edits as a macro, then replays it across other files or selections.
* Enables column mode so you can select, insert, or delete a rectangular block of text across many lines at once.
* Restores your open tabs, cursor positions, and unsaved buffers the next time the program starts.
* Searches and replaces across the current file or across all open tabs using plain text or regular expressions.
* Detects file encoding and line endings and lets you convert between them when saving.

## Why It's Useful

Anyone who has tried to open a 200 MB log file in Notepad knows the wait. Nodepadqq 2 opens large text files without freezing the window, and its search jumps to matches instead of scrolling from the top. That matters when you are reading a stack trace or a data dump and need to find one line.

Editing the same column in fifty rows by hand is slow and error-prone. Column editing lets you place one cursor across many lines and type once, which is the difference between a minute and an afternoon when you are reformatting a CSV export or aligning a list of values.

Macro recording solves the repetitive part of research and development work: stripping prefixes, adding quotes around fields, or converting each line of a file to a different form. You record the edits once on one file, then replay them on the rest of the batch. Session restore means a crash or a reboot does not cost you the twelve tabs you had arranged for a project.

## Getting Started

1. Download the Nodepadqq 2 installer from the releases page and run it, accepting the default install location.
2. Launch Nodepadqq 2 from the Start menu and open a file with File > Open, or drag a file onto the window.
3. Open Settings > Editor and enable "Restore session on startup" so your tabs survive a restart.
4. Open a source file, click the language selector in the bottom-right status bar, and confirm the syntax highlighting matches the file type.
5. Press Ctrl+F to search for a word in the file, then close and reopen the program to check that your tabs came back.

## Common Tasks

**Reformat a CSV column.** Open the file, press Alt+C to toggle column mode, drag down the column you want to change, and type the replacement text. All selected lines update at once.

**Record and replay a macro.** Click Macro > Start Recording, perform the edits on one file, then click Macro > Stop. Use Macro > Run on Each Open Tab to apply the same edits to the other files.

**Compare two versions of a file.** Open both files as tabs, then choose View > Compare Tabs. Differences are highlighted line by line so you can spot changes without leaving the editor.

**Convert line endings before committing.** Open the file and check the status bar for CRLF or LF. Click it to switch, then save. This avoids mixed line endings showing up as whole-file diffs in Git.

## FAQ

### Does Nodepadqq 2 handle very large files without freezing?

Yes. It is designed to open files well beyond what Notepad manages, and it loads them without blocking the window. Very large files may take a moment to index for search, but editing stays responsive.

### Can I use regular expressions in Find and Replace?

Yes. Open the Find dialog with Ctrl+F, check the "Regular expression" box, and enter your pattern. The same option is available in Replace across open tabs.

### Where does Nodepadqq 2 store its settings and session data?

Settings, macros, and session state are kept in your user profile under the Nodepadqq application data folder. You can back that folder up or copy it to another machine to carry your setup across.

### Can I open files with a different encoding than the one detected?

Yes. If a file shows garbled characters, use Encoding in the status bar to pick the correct one, such as UTF-8 or Windows-1252. Nodepadqq 2 re-reads the file with the chosen encoding, and you can save it back in that form.

## Notes

Nodepadqq 2 is distributed by the Nodepadqq project. Windows is a trademark of Microsoft Corporation. Other product and company names mentioned here are the property of their respective owners.