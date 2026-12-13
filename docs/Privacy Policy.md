## Privacy policy
Code-Prüfer runs entirely on the user's computer. It has no user accounts, no telemetry,
no analytics and no crash reporting, and it does not send code, tasks, test cases or any
other user data to the author or to third parties.

This program will not transfer any information to other networked systems unless specifically requested by the user or the person installing or operating it. The following connections are the only exceptions or are started on request, and none of them transmits user code, tasks or test cases:

Started without a click:

- **Update check (installed versions only, can be turned off):** about five seconds
  after the start and then at most once a day (default; weekly or never in the
  settings), and when the user clicks "Jetzt nach Updates suchen", the app downloads
  `https://github.com/bernhardgoetz/codechecker/releases/latest/download/latest.json`
  over HTTPS, and on "Jetzt aktualisieren" the installer it names from the same GitHub
  release. No user data is sent (GitHub sees the IP address and a generic user agent);
  every update is verified against the project's update signing key before it is
  installed. Builds without that key and the portable Windows version never check.
  GitHub's privacy statement applies:
  <https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement>.
- **Runner images (container engine):** the user's container engine (Podman)
  pulls the runner images from the GitHub Container Registry `ghcr.io` when a check or a
  test generation is started and the image is neither installed nor contained in the
  installer, or when the user clicks "Images aktualisieren". At start-up the app only
  loads the images bundled with the installer and never downloads them. GitHub's privacy
  statement applies:
  <https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement>.
- **Podman virtual machine:** the app starts Podman on its own when it is not running. If Podman has no virtual machine
  yet, the app runs `podman machine init` once, which makes Podman download its virtual
  machine image from the Podman project's servers (several hundred MB). The app itself
  sends nothing; Podman's own behaviour and the policies of its image hosts apply.

Started only on request:

- **AI model download (optional):** when the user clicks the download button in the
  model manager, the selected model file is downloaded from `huggingface.co` (and its
  hosts `*.huggingface.co`, `hf.co`, `*.hf.co`). Only a regular HTTPS file download is
  performed; no user data is sent. Hugging Face's privacy policy applies:
  <https://huggingface.co/privacy>.
- **Podman installation (Windows):** if Podman is missing and the user agrees (installer
  page "Podman" or the button "Podman installieren" in the app), the official Podman
  installer bundled with Code-Prüfer is installed for the current user. No download takes
  place; the installer is part of the Code-Prüfer package (version and SHA-256 pinned).
- Links to the Podman website and to the project's release page are opened in the user's
  browser only when the user clicks them.

Local only and outside the application:

- **Log file of the AI runtime:** the app writes `ki-laufzeit.log` (at most 5 MiB plus
  one older file) to its local log folder (Windows:
  `%LOCALAPPDATA%\de.bernhardgoetz.codepruefer\logs`, macOS:
  `~/Library/Logs/de.bernhardgoetz.codepruefer`). It records starts, restarts, errors
  and the status messages of the bundled AI runtime, never task texts, code, prompts or
  answers; the runtime's access key and the user's home folder are masked. The file is
  never sent anywhere; the user can open its folder in the app ("Log-Ordner öffnen") and
  decide to share it.
- The app talks to the local container engine (socket or named pipe) and to the bundled
  AI runtime on `127.0.0.1` (started with `--offline`). User code is executed in
  containers **without network access**.
- Podman, once installed and started, may contact external servers according to its own
  settings; this is outside Code-Prüfer. Since version 1.2.0 Code-Prüfer no longer uses
  Docker Desktop; an existing installation is left untouched.
