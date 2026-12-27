import { useEffect, useState } from "react";
import { App } from "./App";
import { SignIn } from "./SignIn";
import { onPublikGate, publikGateState, type PublikGate } from "./api";

// The app mounts only once the person is signed in, so no settings, history or
// permission is touched before that.
export function Root() {
  const [gate, setGate] = useState<PublikGate>({ screen: "checking", message: null });

  useEffect(() => {
    let stop = () => {};
    let gone = false;
    void onPublikGate(setGate).then((unlisten) => {
      if (gone) return unlisten();
      stop = unlisten;
      // After listening, so a change in between is not lost.
      void publikGateState().then(setGate);
    });
    return () => {
      gone = true;
      stop();
    };
  }, []);

  return gate.screen === "open" ? <App /> : <SignIn gate={gate} />;
}
