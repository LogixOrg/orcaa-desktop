# Changelog

Entries here are **user-facing**: the section matching the released version is
what the branded update window shows every user under "What's new". Keep bullets
short, benefit-first, and free of internal jargon (English — the update window's
localized fallback covers builds released without an entry).

The release workflow's `manifest` job reads the `## <version>` section verbatim;
no entry → users see the generic "Improvements and fixes." line and CI emits a
warning. Adding the entry is part of the version-bump checklist in the README.

## 1.7.0

- The start, sign-in and connection screens wear ORCAA's new navy glass design, matching the refreshed app in light and dark.

## 1.6.0

- Switch between permitted pages, pin a frequent task and return to recent work from Workspace.
- See identifying details alongside search matches and retry an interrupted search.
- Sign-in, connection recovery and updates show the same network design even before the app connects.

## 1.5.0

- Open Team inbox from the system tray in workspaces where you have access.
- Sign-in, loading and update windows follow the workspace design and respect reduced motion.

## 1.4.11

- Desktop menus, sign-in and update prompts now follow German, Spanish, French, Brazilian Portuguese and Shona system settings.

## 1.4.10

- Eligible Egyptian factories can review and sign tax documents with their registered Windows token from Company Sales.

## 1.4.9

- Connecting your Google Business Profile now finishes back inside the app: Google opens in your browser, and once you approve, ORCAA returns to the settings page on its own.

## 1.4.8

- The app now shows the ORCAA name consistently — window title, tray, installer, Start menu and printed label jobs.

## 1.4.7

- Barcode labels that don't print now say why — printer off, unplugged, out of labels, or stuck in the Windows queue — instead of quietly reporting success.
- Clear stuck print jobs from inside ORCAA with one click, then print again.

## 1.4.6

- Stronger account protection: ORCAA can now recognise this computer to keep blocked accounts out.

## 1.4.4

- Restore macOS downloads for Intel and Apple Silicon.
- Enter payment details and see confirmation inside ORCAA, in Arabic or English.
- Resume an unfinished checkout and return safely after bank verification.

## 1.4.3

- Enter payment details and see confirmation inside ORCAA, in Arabic or English.
- Resume an unfinished checkout without creating the purchase again.
- Return to ORCAA safely after required bank verification.

## 1.4.2

- ORCAA now runs on Windows 7. A dedicated build for Windows 7 SP1 counter PCs
  (64-bit and 32-bit) with everything the register needs: silent receipt,
  kitchen and label printing, the cash drawer, kiosk mode and automatic
  updates. Notifications there appear inside ORCAA and flash the taskbar
  instead of Windows toasts. Download it from orcaa.cloud/downloads.
- Nothing changes on Windows 10 and 11, macOS or Linux.

## 1.3.4

- One ORCAA app for everyone. The separate ORCAA Admin app is retired — sign in
  as you always do and ORCAA opens on the right workspace for your account.
- Summon ORCAA from anywhere with Ctrl+Shift+O, whichever workspace you land in.

## 1.2.0

- POS Station: instant receipt printing with no print dialog on thermal
  printers (network or serial), automatic cash-drawer opening on cash sales,
  and a printer test page — set it up in Point of Sale settings.
- Kiosk mode for counter PCs: launch with --kiosk and the app starts
  fullscreen, ready for the register.
- A one-time offer to start ORCAA with your computer, so notifications reach
  you all day.
- A branded ORCAA titlebar: the app's own top bar now doubles as the window
  titlebar on Windows, with the window buttons built in — no more generic
  system frame. On Mac the familiar traffic lights stay.
- Unread badge on the taskbar (Windows) and dock (Mac): see at a glance that
  something needs you, even after a toast has gone.
- Summon ORCAA from anywhere with Ctrl+Shift+O (admin app: Ctrl+Shift+A).
- Tray quick actions: jump straight to Point of Sale or your Dashboard from
  the tray icon's menu.
- Update prompts now show real release notes instead of a generic line.
- Security hardening of the app's built-in pages.
- Signed Windows installer (no more SmartScreen warning) once Azure Trusted
  Signing secrets are configured.

## 1.1.6

- Improvements and fixes.
