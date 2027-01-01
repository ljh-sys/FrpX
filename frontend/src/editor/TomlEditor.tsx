import {
  forwardRef,
  useEffect,
  useImperativeHandle,
  useRef,
} from "react";
import { EditorState } from "@codemirror/state";
import { EditorView, keymap, lineNumbers } from "@codemirror/view";
import {
  defaultKeymap,
  history,
  historyKeymap,
  indentWithTab,
  isolateHistory,
} from "@codemirror/commands";
import {
  HighlightStyle,
  StreamLanguage,
  indentUnit,
  syntaxHighlighting,
} from "@codemirror/language";
import { tags } from "@lezer/highlight";
import { toml } from "@codemirror/legacy-modes/mode/toml";

// Token colors from the legacy CodeMirror 5 "eclipse" theme.
const eclipseHighlightStyle = HighlightStyle.define([
  { tag: tags.keyword, color: "#7F0055", fontWeight: "bold" },
  { tag: tags.comment, color: "#3F7F5F" },
  { tag: tags.string, color: "#2A00FF" },
  { tag: tags.special(tags.string), color: "#f50" },
  { tag: tags.number, color: "#164" },
  { tag: tags.atom, color: "#219" },
  { tag: tags.propertyName, color: "black" },
  { tag: tags.bracket, color: "#cc7" },
  { tag: tags.variableName, color: "black" },
  { tag: tags.special(tags.variableName), color: "#0000C0" },
  { tag: tags.definition(tags.variableName), color: "#00f" },
  { tag: tags.standard(tags.variableName), color: "#30a" },
  { tag: tags.typeName, color: "#0000C0" },
  { tag: tags.modifier, color: "#555" },
  { tag: tags.operator, color: "black" },
  { tag: tags.meta, color: "#FF1717" },
  { tag: tags.invalid, color: "#f00" },
  { tag: tags.link, color: "#219" },
  { tag: tags.tagName, color: "#170" },
  { tag: tags.attributeName, color: "#00c" },
]);

const extensions = [
  lineNumbers(),
  history(),
  keymap.of([...defaultKeymap, ...historyKeymap, indentWithTab]),
  StreamLanguage.define(toml),
  syntaxHighlighting(eclipseHighlightStyle),
  EditorState.tabSize.of(2),
  indentUnit.of("  "),
  // Reuse the legacy `.editor-wrapper .CodeMirror` sizing/font rules.
  EditorView.editorAttributes.of({ class: "CodeMirror" }),
];

export interface TomlEditorHandle {
  getValue: () => string;
  setValue: (content: string) => void;
  focus: () => void;
}

const TomlEditor = forwardRef<TomlEditorHandle>(function TomlEditor(
  _props,
  ref
) {
  const hostRef = useRef<HTMLDivElement>(null);
  const viewRef = useRef<EditorView | null>(null);

  useEffect(() => {
    const view = new EditorView({
      state: EditorState.create({ extensions }),
      parent: hostRef.current!,
    });
    viewRef.current = view;
    return () => {
      view.destroy();
      viewRef.current = null;
    };
  }, []);

  useImperativeHandle(
    ref,
    () => ({
      getValue: () => viewRef.current?.state.doc.toString() ?? "",
      setValue: (content: string) => {
        const view = viewRef.current;
        if (!view) return;
        view.dispatch({
          changes: { from: 0, to: view.state.doc.length, insert: content },
          annotations: isolateHistory.of("full"),
        });
      },
      focus: () => viewRef.current?.focus(),
    }),
    []
  );

  return <div className="editor-wrapper" ref={hostRef} />;
});

export default TomlEditor;
