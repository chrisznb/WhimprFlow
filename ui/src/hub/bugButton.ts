// The "Report a Bug" button at the top right of every Hub screen, the sign-in
// included. Button and page come from publik (publik-report.js); this file
// gives them the look, the language and the way out through Rust.

import "./publik-report.js";
import { t } from "../i18n";
import { appVersion, onReportBug, sendBugReport } from "./api";
import { theme } from "./theme";

// The names of WORDS in publik-report.js.
const WORDS = [
  "title", "close", "what", "whatHint", "pictures", "picture", "add", "remove", "badPicture",
  "email", "emailHint", "badEmail", "also", "key", "send", "sending", "sent", "thanks", "done",
  "failed", "kept",
];

const visited: string[] = [];

/// Fixed page names only: they go into the report.
export function notePage(page: string) {
  visited.push(page);
  if (visited.length > 8) visited.shift();
}

/// Call it again after a language change: the label of the button is read here.
export function mountBugButton(version?: string) {
  PublikReport.mount({
    app: "WhimprFlow",
    ...(version && { version }),
    colors: {
      bg: theme.cardBg,
      surface: theme.track,
      text: theme.textStrong,
      muted: theme.textMuted,
      line: theme.borderStrong,
    },
    pages: () => visited,
    lang: () => Object.fromEntries(WORDS.map((w) => [w, t(`bug.${w}`)])),
    signedIn: true,
    send: sendBugReport,
  });
}

export async function setUpBugButton() {
  mountBugButton(await appVersion());
  void onReportBug(() => PublikReport.openReport());
  // The tray opened this window for the report (show_hub in lib.rs).
  if (location.hash === "#report-bug") {
    history.replaceState(null, "", location.pathname);
    PublikReport.openReport();
  }
}
