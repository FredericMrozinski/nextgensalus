# Task A: the original way

**Note the time when you start.** 

## The situation

The plugin **Study Task A** has a Python backend that needs the package **numpy**.
Right now, the backend can't start: if you open the plugin in Salus, the Salus
terminal shows

```
.venv/bin/python: not found
```

Salus starts the backend through the script `backend/run.sh` (already written for you).
It runs the backend with the Python of a **virtual environment** in `backend/.venv`,
which should contain the packages the backend needs. That environment doesn't exist yet.

## Your goal

Make the backend start, **the way Salus plugins currently do it** (see below).

The plugin is located at:

```
~/.local/share/salus/plugins/org.study.task-a
```

This folder is not shown in the file explorer. Open or create its files from the terminal, e.g.
`cd ~/.local/share/salus/plugins/org.study.task-a` and then `code <file name>`.

## How plugins currently set up their Python environment
- The plugin deliberately has **no** `requirements.txt` and **no** `setup.sh` script yet:
  creating them is your task.
- The packages that a backend needs must be listed in a file **`backend/requirements.txt`**,
  one package name per line.
- The plugin must contain a **setup script** (for example `backend/setup.sh`) that creates
  the virtual environment in `backend/.venv` and installs the packages from
  `requirements.txt` into it.
- Salus does **not** run this script. Whoever installs the plugin runs it **by hand**,
  once, before the plugin is used (and again after updates).

Useful commands:

- create a virtual environment: `python3 -m venv <folder>`
- install packages into it: `<folder>/bin/pip install -r <requirements file>`
- make a script executable: `chmod +x <script>`; run it: `./<script>`
- a shell script starts with the line `#!/bin/sh`

## Check your result

1. Restart Salus (see the start-here instructions: Ctrl+C, `dx serve --hot-reload false`,
   reload the browser tab).
2. Open **Study Task A**.
3. It works if the box in the plugin's panel shows a line like

   ```
   backend: frontend 30001 attached as component 'main'
   ```

   OR if the Salus terminal shows `[SALUS SDK - INFO] Connected to framework`.

**Troubleshooting:**

- `.venv/bin/python: not found`: the virtual environment doesn't exist in `backend/.venv`.
- `ModuleNotFoundError: No module named 'numpy'`: the environment exists, but numpy isn't installed in it.

**Note the time when you're done**, and go back to the questionnaire.