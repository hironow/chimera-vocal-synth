import { useState } from "react";
import { useStore } from "../store.ts";
import { Menu } from "./Controls.tsx";
import { VOICE_PRESETS } from "../../wasm/voice-presets.ts";

const BUILTIN = "b:";
const USER = "u:";

/**
 * The voice presets: the built-in characters and the voices saved in this browser, beside the
 * body's own three-and-a-triangle control. The select shows the last applied preset; turning a
 * knob afterwards doesn't clear it (the settings live on regardless).
 */
export function VoicePresets() {
  const saved = useStore((s) => s.voicePresets);
  const applyVoice = useStore((s) => s.applyVoice);
  const saveVoicePreset = useStore((s) => s.saveVoicePreset);
  const deleteVoicePreset = useStore((s) => s.deleteVoicePreset);
  const [pick, setPick] = useState("");
  const [naming, setNaming] = useState<string | null>(null);

  const options = [
    ...VOICE_PRESETS.map((p) => ({ value: BUILTIN + p.name, label: p.name })),
    ...Object.keys(saved).sort().map((n) => ({ value: USER + n, label: n })),
  ];
  const apply = (v: string) => {
    const p = v.startsWith(BUILTIN) ? VOICE_PRESETS.find((x) => BUILTIN + x.name === v) : saved[v.slice(USER.length)];
    if (!p) return;
    applyVoice(p);
    setPick(v);
  };
  return (
    <div className="voice-presets">
      <Menu
        label="Voice preset"
        value={pick}
        options={[{ value: "", label: "Voice…", disabled: true }, ...options]}
        onChange={apply}
      />
      <button className="voice-save" title="Save the current voice (body, sound, articulators) as a preset" onClick={() => setNaming(naming === null ? "" : null)}>
        Save
      </button>
      {pick.startsWith(USER) && (
        <button
          className="voice-delete"
          title={`Delete the saved voice ${pick.slice(USER.length)}`}
          onClick={() => {
            deleteVoicePreset(pick.slice(USER.length));
            setPick("");
          }}
        >
          Delete
        </button>
      )}
      {naming !== null && (
        <input
          className="voice-name"
          autoFocus
          placeholder="Preset name"
          value={naming}
          onChange={(e) => setNaming(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Enter" && naming.trim()) {
              saveVoicePreset(naming.trim());
              setNaming(null);
            }
            if (e.key === "Escape") setNaming(null);
          }}
          onBlur={() => setNaming(null)}
        />
      )}
    </div>
  );
}
