# Task B: the new way

**Note the time when you start.** 

## The situation

The plugin **Study Task B** is in the same state as Task A's plugin was at the start:
its backend needs **numpy**, and opening the plugin fails with

```
.venv/bin/python: not found
```

because the virtual environment in `backend/.venv`, which `backend/run.sh`
(already written for you) uses to start the backend, doesn't exist yet.

## Your goal

Make the backend start, **using the new manifest options** described below.

The plugin is located at:

```
~/.local/share/salus/plugins/org.study.task-b
```

As before, open or create its files from the terminal, e.g.
`cd ~/.local/share/salus/plugins/org.study.task-b` and then `code <file name>`.

## The new way: declare the environment in the manifest

Every plugin has a `manifest.toml`. In its `[backend]` section, a plugin can now
declare which Python version and which packages its backend needs:

```toml
[backend]
entrypoint = "backend/run.sh"
lifetime = "panel"
python-version = "3.11"
requirements = "backend/requirements.txt"
```

- `python-version`: the Python version for the backend (e.g. `"3.11"`). If it isn't
  installed on the machine, Salus downloads it.
- `requirements`: (once again, your task to create it) the path to a requirements file (relative to the plugin folder),
  listing the packages, one per line.

When Salus starts, it notices the new or changed declaration, and **automatically**
creates the virtual environment in `backend/.venv` with that Python version and installs
the packages. You can watch this in the Salus terminal (lines starting with
`Installing plugin`). No setup script and no manual step are needed.

## Check your result

1. Restart Salus (Ctrl+C, `dx serve --hot-reload false`, reload the browser tab),
   and watch the Salus terminal while it starts.
2. Open **Study Task B**.
3. It works if the box in the plugin's panel shows a line like

   ```
   backend: frontend 30001 attached as component 'main'
   ```

   OR if the Salus terminal shows `[SALUS SDK - INFO] Connected to framework`.

**Important:** Salus installs a plugin when it is new, or when its `version` in the
`[description]` section of the manifest changed. This plugin is already known to
Salus, so after changing the manifest, **increase its version**.

**Troubleshooting:**

- Salus prints an error about the manifest: check the spelling of the new keys and
  that the requirements file exists at the given path.
- `ModuleNotFoundError: No module named 'numpy'`: the environment exists, but numpy
  isn't listed in the requirements file.

**Note the time when you're done**, and go back to the questionnaire.