import { describe, expect, it } from "vitest";
import { extractValue, getLogClass, validateTOML } from "./utils";

describe("extractValue", () => {
  it("extracts a quoted string value", () => {
    expect(extractValue('serverAddr = "example.com"', "serverAddr")).toBe(
      "example.com"
    );
  });

  it("extracts an unquoted value", () => {
    expect(extractValue("serverPort = 7500", "serverPort")).toBe("7500");
  });

  it("returns empty string when the key is missing", () => {
    expect(extractValue('serverAddr = "a"', "serverPort")).toBe("");
  });

  it("returns empty string for empty content", () => {
    expect(extractValue("", "serverAddr")).toBe("");
  });

  it("ignores leading whitespace", () => {
    expect(extractValue('  serverAddr = "a.com"  ', "serverAddr")).toBe(
      "a.com"
    );
  });

  it("returns the first matching line", () => {
    const content = 'serverAddr = "first"\nserverAddr = "second"';
    expect(extractValue(content, "serverAddr")).toBe("first");
  });

  it("skips lines without '='", () => {
    expect(extractValue("serverAddr\nserverAddr = \"a\"", "serverAddr")).toBe(
      "a"
    );
  });

  it("matches key prefixes like the legacy implementation", () => {
    // Legacy uses startsWith, so serverAddrExtra also matches serverAddr.
    expect(extractValue('serverAddrExtra = "x"', "serverAddr")).toBe("x");
  });

  it("works in a full config with comments and sections", () => {
    const content = [
      "# comment",
      'serverAddr = "frp.example.com"',
      "serverPort = 7000",
      "",
      "[[proxies]]",
      'name = "ssh"',
    ].join("\n");
    expect(extractValue(content, "serverAddr")).toBe("frp.example.com");
    expect(extractValue(content, "serverPort")).toBe("7000");
    expect(extractValue(content, "name")).toBe("ssh");
  });
});

describe("validateTOML", () => {
  it("accepts a valid minimal config", () => {
    const content = [
      'serverAddr = "example.com"',
      "serverPort = 7000",
      "",
      "[[proxies]]",
      'name = "ssh"',
      'type = "tcp"',
      "localPort = 22",
    ].join("\n");
    expect(validateTOML(content)).toEqual([]);
  });

  it("ignores comments and blank lines", () => {
    expect(validateTOML("# comment\n\n   \n# another")).toEqual([]);
  });

  it("accepts single-quoted strings", () => {
    expect(validateTOML("key = 'value'")).toEqual([]);
  });

  it("reports a missing closing bracket with line number", () => {
    expect(validateTOML("[proxies")).toEqual(["1:缺少]", "缺少]"]);
  });

  it("reports a missing ]] for array-of-tables", () => {
    expect(validateTOML("[[proxies]")).toEqual(["1:缺少]]", "缺少]"]);
  });

  it("reports an empty table name", () => {
    expect(validateTOML("[]")).toEqual(["1:空表名"]);
  });

  it("reports an extra closing bracket", () => {
    expect(validateTOML("a = 1]")).toEqual(["1:多余]"]);
  });

  it("reports an unclosed bracket at end of text", () => {
    expect(validateTOML("[")).toEqual(["1:缺少]", "缺少]"]);
  });

  it("reports an empty key", () => {
    expect(validateTOML("= 1")).toEqual(["1:空键名"]);
  });

  it("reports an empty value", () => {
    expect(validateTOML("a =")).toEqual(["1:空值"]);
  });

  it("reports an unclosed double quote", () => {
    expect(validateTOML('a = "abc')).toEqual(["1:引号未闭合"]);
  });

  it("reports an unclosed single quote", () => {
    expect(validateTOML("a = 'abc")).toEqual(["1:引号未闭合"]);
  });

  it("reports a lone quote character", () => {
    expect(validateTOML('a = "')).toEqual(["1:引号未闭合"]);
  });

  it("uses correct line numbers for later errors", () => {
    const content = 'serverAddr = "a"\n\n[proxy\nname = "x"';
    expect(validateTOML(content)).toEqual(["3:缺少]", "缺少]"]);
  });

  it("collects multiple errors", () => {
    const content = "= 1\nb =";
    expect(validateTOML(content)).toEqual(["1:空键名", "2:空值"]);
  });
});

describe("getLogClass", () => {
  it("maps structured levels", () => {
    expect(getLogClass("error", "anything")).toBe("log-error");
    expect(getLogClass("warn", "anything")).toBe("log-warn");
    expect(getLogClass("info", "anything")).toBe("log-info");
    expect(getLogClass("debug", "anything")).toBe("log-info");
  });

  it("prefers the structured level over keywords", () => {
    expect(getLogClass("info", "error happened")).toBe("log-info");
  });

  it("falls back to keyword matching without a level", () => {
    expect(getLogClass("", "Connection ERROR occurred")).toBe("log-error");
    expect(getLogClass("", "login failed")).toBe("log-error");
    expect(getLogClass("", "Warning: slow response")).toBe("log-warn");
    expect(getLogClass("", "started successfully")).toBe("");
  });

  it("is case-insensitive for keywords", () => {
    expect(getLogClass("", "FaIl")).toBe("log-error");
    expect(getLogClass("", "WARN")).toBe("log-warn");
  });
});
