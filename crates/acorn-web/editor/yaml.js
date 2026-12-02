import { syntaxTree } from "@codemirror/language";
import { Decoration, ViewPlugin } from "@codemirror/view";

// The YAML parser leaves plain primitives and block values without semantic color tags.
export const yamlScalarHighlighting = ViewPlugin.fromClass(class {
    constructor(view) { this.decorations = yamlScalarHighlights(view.state, view.visibleRanges); }
    update(update) {
        if (update.docChanged || update.viewportChanged || syntaxTree(update.startState) !== syntaxTree(update.state)) this.decorations = yamlScalarHighlights(update.state, update.view.visibleRanges);
    }
}, { decorations: plugin => plugin.decorations });

function scalarClass(text) {
    const number = /^[+-]?(?:0x[\da-f]+|0o[0-7]+|(?:\d+(?:\.\d*)?|\.\d+)(?:e[+-]?\d+)?|\.inf|\.nan)$/i.test(text);
    return /^(?:true|false)$/i.test(text) ? "tok-bool" : /^(?:null|~)$/i.test(text) ? "tok-atom" : number ? "tok-number" : null;
}
export function yamlScalarHighlights(state, ranges) {
    const marks = [];
    for (const range of ranges) {
        syntaxTree(state).iterate({ from: range.from, to: range.to, enter(node) {
            const plain = node.name === "Literal" && node.node.parent?.name !== "Key";
            const className = node.name === "BlockLiteralContent" ? "tok-string" : plain ? scalarClass(state.sliceDoc(node.from, node.to)) : null;
            const from = Math.max(node.from, range.from);
            const to = Math.min(node.to, range.to);
            if (className && from < to) marks.push(Decoration.mark({ class: className }).range(from, to));
        } });
    }
    return Decoration.set(marks, true);
}
