import { useState } from "react";
import { call } from "./api";
import { describeError } from "./format";
import { appText } from "./labels";
import type { BridgeInfo } from "./types";
import { Button, Hint } from "./ui";

type Command = "set_up_bridge" | "remove_bridge";

/**
 * macOS: the bridge FM27 has to load before the app can reach it. Until it is set up, shows how far it is, sets it up,
 * and gives the launch option to enter in Steam by hand while Steam runs. Once it is, only offers to remove it.
 */
export function BridgeSetup(props: { bridge: BridgeInfo; busy: boolean; onChange: (bridge: BridgeInfo) => void }) {
  const { bridge, busy, onChange } = props;
  const text = appText.connect.bridge;
  const [working, setWorking] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [copied, setCopied] = useState(false);
  const launchOptionSet = bridge.accounts.some((account) => account.loadsBridge);

  const change = async (command: Command) => {
    setWorking(true);
    setError(null);
    try {
      onChange(await call<BridgeInfo>(command));
    } catch (e) {
      setError(describeError(e));
      // Setting up can stop halfway, with the library installed and the launch option not set.
      const now = await call<BridgeInfo | null>("bridge_status").catch(() => null);
      if (now) {
        onChange(now);
      }
    } finally {
      setWorking(false);
    }
  };

  const copy = async () => {
    try {
      await navigator.clipboard.writeText(bridge.launchOption);
      setCopied(true);
    } catch {
      setCopied(false);
    }
  };

  const remove = (
    <Button onClick={() => void change("remove_bridge")} disabled={busy || working}>
      {text.remove}
    </Button>
  );

  if (bridge.ready) {
    return (
      <div className="bridge-undo">
        {remove}
        {error && <Hint tone="error">{error}</Hint>}
      </div>
    );
  }

  return (
    <div className="bridge">
      <h3>{text.title}</h3>
      <p className="muted">{text.intro}</p>
      <dl className="facts">
        <dt>{text.library}</dt>
        <dd>{bridge.installed ? text.installed : text.missing}</dd>
        <dt>{text.launchOption}</dt>
        <dd>{launchOptionSet ? text.set : text.notSet}</dd>
      </dl>

      {bridge.steamRunning && !error && <Hint>{text.steamRunning}</Hint>}
      {error && <Hint tone="error">{error}</Hint>}

      <div className="bridge-actions">
        <Button variant="primary" onClick={() => void change("set_up_bridge")} disabled={busy || working}>
          {text.setUp}
        </Button>
        {(bridge.installed || launchOptionSet) && remove}
      </div>

      <div className="bridge-manual">
        <p className="muted">{text.manual}</p>
        <div className="launch-option">
          <code>{bridge.launchOption}</code>
          <Button onClick={() => void copy()}>{copied ? text.copied : text.copy}</Button>
        </div>
      </div>
    </div>
  );
}
