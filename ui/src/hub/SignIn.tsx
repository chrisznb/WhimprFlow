import { t } from "../i18n";
import { font } from "../tokens/values";
import { theme } from "./theme";
import { Button } from "./ui";
import { publikGatePress, type PublikGate } from "./api";

// "Sign in with publik", in front of everything else. Rust decides which
// screen is up (src-tauri/src/publik_gate.rs); this only draws it.
export function SignIn({ gate }: { gate: PublikGate }) {
  const offline = gate.screen === "unreachable";
  const signIn = gate.screen === "sign_in" || gate.screen === "signing_in";

  return (
    <div
      style={{
        height: "100vh",
        display: "flex",
        alignItems: "center",
        justifyContent: "center",
        background: theme.pageBg,
        color: theme.textBody,
        fontFamily: font.ui,
        padding: 24,
      }}
    >
      <main aria-live="polite" style={{ width: 460, maxWidth: "100%" }}>
        <h1
          style={{
            fontFamily: font.serif,
            fontSize: 30,
            fontWeight: 600,
            color: theme.textStrong,
            margin: "0 0 10px",
          }}
        >
          {t(offline ? "gate.offlineTitle" : signIn ? "gate.title" : "gate.checking")}
        </h1>
        {offline && (
          <>
            <p style={{ lineHeight: 1.5, margin: "0 0 8px" }}>
              {gate.message ? t("gate.refused", { message: gate.message }) : t("gate.offline")}
            </p>
            <p style={{ color: theme.textMuted, lineHeight: 1.5, margin: "0 0 22px" }}>
              {t("gate.offlineHint")}
            </p>
            <Button onClick={() => void publikGatePress()}>{t("gate.retry")}</Button>
          </>
        )}
        {signIn && (
          <>
            <p style={{ lineHeight: 1.5, margin: "0 0 8px" }}>{t("gate.body")}</p>
            <p style={{ color: theme.textMuted, lineHeight: 1.5, margin: "0 0 22px" }}>
              {t("gate.privacy")}
            </p>
            <Button
              onClick={() => void publikGatePress()}
              disabled={gate.screen === "signing_in"}
            >
              {t(gate.screen === "signing_in" ? "gate.signingIn" : "gate.signIn")}
            </Button>
          </>
        )}
      </main>
    </div>
  );
}
