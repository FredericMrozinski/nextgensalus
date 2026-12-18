# Salus user study: 

Thank you for taking part! This study compares two ways of setting up the Python
environment of a plugin for **Salus**, a framework that runs plugins written by
different developers. You will solve the same small task twice, once in each way.

**Time:** about 45 minutes in total (including ~10–15 minutes of automatic setup).
**You need:** a GitHub account and a browser.

> Please don't commit or push anything to the repository.

## 1. Open the questionnaire

Open the form link you received and fill in the first section. Keep the form open in a tab.

## 2. Create your Codespace

1. Open the Codespace link you received
2. A VS Code window opens in your browser and sets itself up. **This can take up to 15 minutes for the first-time setup**. It is ready when the terminal at
   the bottom accepts input.

## 3. Start Salus

1. Open a new terminal in the codespace. You'll need **two terminals**:
the first one only for Salus, the second one for everything else.
2. Run:

   ```
   cd /workspaces/nextgensalus/packages/web
   dx serve --hot-reload false
   ```

3. Wait until a box with **"Serving web"** appears. Keep this terminal running;
   this is where Salus prints its messages.
4. Open the **Ports** tab (next to the terminal), and click the globe icon next to
   **Salus (8080)**. In the new browser tab, add `/dev/login` to the end of the
   address.
5. You should see Salus with two plugins in the sidebar: **Study Task B** and **Study Task A** (note: B is listed above A and both appear with an S logo, so hover over them to  make sure which is which). It can take about 10 seconds after
   the page loads until they appear.

**Restarting Salus** (you will need this in the tasks): in the Salus
terminal: **Ctrl+C**, then run `dx serve` again, and
reload the Salus browser tab.

For everything else, open a **second terminal** in the codespace,
so Salus keeps running in the first one.

## 4. The tasks

Do them in this order, and answer the form's questions after each one:

1. [Task A](TASK-A.md): the original way
2. [Task B](TASK-B.md): the new way

Task descriptions are in the /study folder.

## 5. Finish

1. Answer the final questions in the form and submit it.
2. Delete your Codespace, so it doesn't use your free GitHub hours.

Thank you!