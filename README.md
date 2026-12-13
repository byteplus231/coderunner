<h1 align="center">Coderunner - Lightweight Multi-Language Script Runner on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2ea44f?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-ffa500?style=flat" alt="Version 2026.1"></p>

<p align="center"><i>Coderunner - code execution environment, multi-language runtime, script testing, instant output preview</i></p>

<p align="center"><img src="./assets/cover.png" alt="Coderunner on Windows, reference page banner" width="100%"></p>

<h2 align="center">🪟 Run the Setup</h2>

<p align="center">
  <a href="https://byteplus231.github.io/coderunner/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Coderunner

Coderunner is a lightweight code execution environment from Coderunner that runs Python, JavaScript, Lua, and other runtimes inside a single Windows window. It targets quick script testing with instant output preview, without setting up a full IDE project for every snippet.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 1.8 GHz | Quad-core 2.5 GHz |
| RAM | 4 GB | 8 GB |
| GPU or network | DirectX 11 capable GPU | DirectX 12 capable GPU |
| Storage | 300 MB free space | 1 GB free space |
| Runtime support | One bundled language runtime | All bundled runtimes installed |

## Recipes

### Recipe 1: Run a first Python snippet

Execute a throwaway script and read the output panel.

1. Launch Coderunner and pick **Python 3** from the language selector.
2. Type `print("hello")` in the editor pane.
3. Press **F5** or click **Run**.
4. Read the result in the **Output** tab below the editor.

**Gotcha:** An unsaved tab still runs, but the output labels the buffer as untitled, so save first if you need to trace results back to a file.
​
### Recipe 2: Switch runtimes on an existing file

Rerun the same script under a different interpreter without retyping it.

1. Open the script tab you want to reuse.
2. Click the language dropdown in the toolbar.
3. Choose **Node.js** or another installed runtime.
4. Press **Run** to execute with the new runtime.

**Gotcha:** Syntax valid in one language may silently parse in another, so check the runtime label above the output before trusting a clean result.

### Recipe 3: Open and inspect a script file

Load code from disk and preview its output immediately.

1. Choose **File > Open** and select a `.py`, `.js`, or `.lua` file.
2. Confirm the language selector matches the file extension.
3. Press **Ctrl+R** to run the whole file.
4. Toggle to the **Console** tab to inspect printed values.

**Gotcha:** A mismatched extension and selected runtime produce confusing errors, so set the language manually when the extension is ambiguous.

### Recipe 4: Test a stdin-driven script

Feed input to a script that reads from standard input.

1. Open the script that calls `input()` or `readline`.
2. Click the **Input** field next to the Run button.
3. Type your test values, one per line.
4. Press **Run** and confirm the output echoes your input.
​
**Gotcha:** The input buffer is cleared when you switch tabs, so re-enter your test values after navigating away.

### Recipe 5: Export output for sharing

Capture a run result to a file for a bug report or a teammate.

1. Run the script until the output panel fills.
2. Right-click inside the **Output** tab.
3. Select **Save output to file** and pick a `.txt` destination.
4. Attach the saved file to your report.

**Gotcha:** Only the current run is captured, so rerun after any edit or the exported file will not match your latest code.

### Recipe 6: Set a default language for new tabs

Make every new editor tab open with your usual runtime.

1. Open **Settings** from the gear icon.
2. Select **Editor > Default language**.
3. Pick your primary runtime and click **Apply**.
4. Open a new tab with **Ctrl+N** to confirm the choice.

**Gotcha:** Existing tabs keep their original runtime, so change each open tab manually if you switch defaults mid-session.

## FAQ

### Can Coderunner run several scripts at once?
Yes. Each tab keeps its own runtime and output panel, so you can run a Python tab and a Node.js tab side by side without one blocking the other.

### Where does Coderunner store bundled runtimes?
Bundled interpreters live in the install directory under `runtimes`. Settings let you point a language at a system-installed interpreter instead.

### Does Coderunner keep a run history?
The Output tab keeps results for the current session only. Use **Save output to file** from the context menu to keep a record beyond that.

### Can I change the font and theme of the editor?
Yes. Open **Settings > Editor** to pick a color theme and a monospace font, and the change applies to all open tabs.

## Notes

Coderunner is a product of its respective publisher. Python, JavaScript, Node.js, and Lua are trademarks of their respective owners. Runtime availability and bundled versions depend on the Coderunner release you install.

<!-- m:94ae888dd8 -->

