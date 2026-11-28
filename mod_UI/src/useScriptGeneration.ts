import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { generateMultiEcosystemScript, type SearchResult } from "./utils";
import type { Ecosystem, Method, Settings } from "./types";

export function useScriptGeneration(
  input: string,
  ecosystem: Ecosystem,
  pipIndex: string,
  condaChannels: string[],
  method: Method,
  settings: Settings,
  rBinaryMirror: string,
  results: SearchResult[],
  inputTooLarge: boolean,
  setStatus: (status: string) => void,
) {
  const [script, setScriptState] = useState("等待输入...");
  const latestScriptRef = useRef("等待输入...");
  const requestSeq = useRef(0);
  // 真值源统一：5 个策略开关全部来自 settings 单一真值源，不再接收独立参数。
  const {
    conditional, installDependencies, showRemoteVersion,
    verifyInstall: appendVerify, parallelInstall,
    cranMirror, privateMirror, rLibPath, archiveGithubMajorGap,
  } = settings;

  function setScript(next: string) {
    latestScriptRef.current = next;
    setScriptState(next);
  }

  useLayoutEffect(() => {
    latestScriptRef.current = "";
  }, [
    input, ecosystem, pipIndex, condaChannels, method, conditional,
    installDependencies, showRemoteVersion, appendVerify, parallelInstall,
    cranMirror, privateMirror, rLibPath, archiveGithubMajorGap, rBinaryMirror, results, inputTooLarge,
  ]);

  useEffect(() => {
    let active = true;
    latestScriptRef.current = "";
    const timer = window.setTimeout(() => {
      const seq = requestSeq.current + 1;
      requestSeq.current = seq;
      if (inputTooLarge) {
        setScript("输入超出限制，无法生成脚本。");
        return;
      }
      if (ecosystem === "pip" || ecosystem === "conda") {
        try {
          setScript(generateMultiEcosystemScript(input, ecosystem, pipIndex, condaChannels));
        } catch (error) {
          setScript("");
          setStatus(`生成失败: ${String(error)}`);
        }
        return;
      }
      invoke<string>("generate_script", {
        input,
        options: {
          method, conditional, installDependencies,
          mirror: ecosystem === "r-binary" ? rBinaryMirror : cranMirror,
          privateMirror,
          rLibPath, archiveGithubMajorGap, appendVerify, parallelInstall,
        },
        results,
        showRemoteVersion,
      }).then((next) => {
        if (active && seq === requestSeq.current) setScript(next);
      }).catch((error) => {
        if (active && seq === requestSeq.current) { setScript(""); setStatus(`生成失败: ${error instanceof Error ? error.message : String(error)}`); }
      });
    }, 120);
    return () => { active = false; window.clearTimeout(timer); };
  }, [
    input, ecosystem, pipIndex, condaChannels, method, conditional,
    installDependencies, showRemoteVersion, appendVerify, parallelInstall,
    cranMirror, privateMirror, rLibPath, archiveGithubMajorGap, rBinaryMirror, results, inputTooLarge, setStatus,
  ]);

  return { script, latestScriptRef, requestSeq, setScript };
}
