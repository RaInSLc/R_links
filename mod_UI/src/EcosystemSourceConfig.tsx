import { useEffect, useState } from "react";
import type { Ecosystem } from "./types";

interface EcosystemSourceConfigProps {
  ecosystem: Ecosystem;
  pipIndex: string;
  condaChannels: string[];
  rBinaryMirror: string;
  searching: boolean;
  onEcosystemChange: (value: Ecosystem) => void;
  onPipIndexChange: (value: string) => void;
  onCondaChannelsChange: (value: string[]) => void;
  onRBinaryMirrorChange: (value: string) => void;
}

export function EcosystemSourceConfig({
  ecosystem,
  pipIndex,
  condaChannels,
  rBinaryMirror,
  searching,
  onEcosystemChange,
  onPipIndexChange,
  onCondaChannelsChange,
  onRBinaryMirrorChange,
}: EcosystemSourceConfigProps) {
  const [condaChannelsText, setCondaChannelsText] = useState(() => condaChannels.join(", "));
  useEffect(() => {
    setCondaChannelsText(condaChannels.join(", "));
  }, [condaChannels]);
  const commitCondaChannels = () => {
    const next = condaChannelsText.split(",").map((channel) => channel.trim()).filter(Boolean);
    onCondaChannelsChange(next);
    setCondaChannelsText(next.join(", "));
  };
  return (
    <>
      <div className="ecosystem-bar">
        <span className="ecosystem-label">包生态</span>
        <div className="ecosystem-tabs">
          {([['r', 'R'], ['r-binary', 'R 二进制'], ['pip', 'Pip'], ['conda', 'Conda']] as const).map(([value, label]) => (
            <button type="button" key={value} className={`button ${ecosystem === value ? "primary" : "ghost"}`} onClick={() => onEcosystemChange(value)} disabled={searching}>{label}</button>
          ))}
        </div>
        <span className="ecosystem-hint">{ecosystem === "r" ? "CRAN / Bioconductor / GitHub" : ecosystem === "r-binary" ? "独立检索预编译 R 包" : ecosystem === "pip" ? "Python 包索引" : "Conda channel"}</span>
      </div>
      {ecosystem === "r-binary" && (
        <div className="source-config-row">
          <label htmlFor="r-binary-mirror">R 二进制镜像</label>
          <input
            id="r-binary-mirror"
            value={rBinaryMirror}
            onChange={(event) => onRBinaryMirrorChange(event.currentTarget.value)}
            placeholder="https://packagemanager.posit.co/cran/latest"
          />
        </div>
      )}
      {ecosystem === "pip" && (
        <div className="source-config-row">
          <label htmlFor="pip-index-url">Index URL</label>
          <input
            id="pip-index-url"
            value={pipIndex}
            onChange={(event) => onPipIndexChange(event.currentTarget.value)}
            placeholder="https://pypi.org"
          />
        </div>
      )}
      {ecosystem === "conda" && (
        <div className="source-config-row">
          <label htmlFor="conda-channels">Channels</label>
          <input
            id="conda-channels"
            value={condaChannelsText}
            onChange={(event) => setCondaChannelsText(event.currentTarget.value)}
            onBlur={commitCondaChannels}
            onKeyDown={(event) => {
              if (event.key === "Enter") {
                event.preventDefault();
                event.currentTarget.blur();
              }
            }}
            placeholder="conda-forge, bioconda"
          />
        </div>
      )}
    </>
  );
}
