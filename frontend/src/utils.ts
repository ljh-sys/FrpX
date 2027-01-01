export function extractValue(content: string, key: string): string {
  for (const line of content.split("\n")) {
    const trimmed = line.trim();
    if (trimmed.startsWith(key) && trimmed.includes("=")) {
      const parts = trimmed.split("=");
      if (parts.length >= 2) {
        return parts[1].trim().replace(/^"(.*)"$/, "$1");
      }
    }
  }
  return "";
}

export function validateTOML(text: string): string[] {
  const errs: string[] = [];
  const lines = text.split("\n");
  let bracketDepth = 0;

  for (let i = 0; i < lines.length; i++) {
    const line = lines[i];
    const trimmed = line.trim();
    const ln = i + 1;

    if (!trimmed || trimmed.startsWith("#")) continue;

    for (const ch of trimmed) {
      if (ch === "[") bracketDepth++;
      if (ch === "]") bracketDepth--;
      if (bracketDepth < 0) {
        errs.push(ln + ":多余]");
        bracketDepth = 0;
      }
    }

    if (trimmed.startsWith("[")) {
      if (trimmed.startsWith("[[")) {
        if (!trimmed.endsWith("]]")) {
          errs.push(ln + ":缺少]]");
          continue;
        }
      } else {
        if (!trimmed.endsWith("]")) {
          errs.push(ln + ":缺少]");
          continue;
        }
      }
      const name = trimmed.replace(/^\[+|\]+$/g, "").trim();
      if (!name) {
        errs.push(ln + ":空表名");
        continue;
      }
      continue;
    }

    if (trimmed.includes("=")) {
      const eqIdx = trimmed.indexOf("=");
      const key = trimmed.substring(0, eqIdx).trim();
      const val = trimmed.substring(eqIdx + 1).trim();

      if (!key) {
        errs.push(ln + ":空键名");
        continue;
      }
      if (val === "") {
        errs.push(ln + ":空值");
        continue;
      }
      if (val.startsWith('"') && (!val.endsWith('"') || val.length < 2)) {
        errs.push(ln + ":引号未闭合");
        continue;
      }
      if (val.startsWith("'") && (!val.endsWith("'") || val.length < 2)) {
        errs.push(ln + ":引号未闭合");
        continue;
      }
    }
  }

  if (bracketDepth > 0) errs.push("缺少]");
  return errs;
}

export function getLogClass(level: string, text: string): string {
  if (level === "error") return "log-error";
  if (level === "warn") return "log-warn";
  if (level === "info") return "log-info";
  if (level === "debug") return "log-info";
  const t = text.toLowerCase();
  if (t.includes("error") || t.includes("fail")) return "log-error";
  if (t.includes("warn")) return "log-warn";
  return "";
}
