#![allow(clippy::expect_used, clippy::indexing_slicing, clippy::unwrap_used)]
use super::*;

fn refused(name: &str, text: &str) -> String {
    Extension::supplied(&[(name, text)]).unwrap_err().to_string()
}

#[test]
fn test_extension_keeps_order_and_reads_settings() {
    let files = [
        ("a.js", "one\r\nline"),
        (
            "menu.JSON",
            r#"{"menu": {"side": "right"}, "transition": "slide", "plugins": ["RevealMenu"]}"#,
        ),
        ("b.js", "two"),
        ("b.css", "p::after { content: '</style>'; }"),
    ];
    let extension = Extension::supplied(&files).unwrap();
    assert_eq!(extension.scripts, ["one\nline", "two"], "line ends match what a browser hashes");
    assert_eq!(extension.styles, ["p::after { content: '<\\/style>'; }"]);
    assert_eq!(extension.names(), ["a.js", "menu.JSON", "b.js", "b.css"]);
    let plugins = Plugins {
        extension,
        ..Plugins::none()
    };
    let start = plugins.start(&["RevealZoom"]);
    assert!(start.contains(r#"[["RevealZoom",RevealZoom]]"#));
    assert!(Plugins::known(&["RevealZoom"]).ends_with(r#"window.deckBuiltin = new Map([["RevealZoom",RevealZoom]]);"#));
    assert!(start.contains(r#"[["RevealMenu",typeof RevealMenu==="undefined"?undefined:RevealMenu]]"#));
    assert!(
        start.contains(r#""transition":"slide""#),
        "a settings file may change what ACORN only suggests"
    );
    assert!(start.contains(r#""width":1280"#));
}
#[test]
fn test_extension_refuses_files_it_cannot_run() {
    assert!(refused("plugin.txt", "").contains("add .js, .css or .json files"));
    assert!(refused("plugin.mjs", "").contains("ES module"));
    assert!(refused("plugin.js", "const a = 1;\nexport default a;").contains("ES module"));
    assert!(refused("plugin.js", "var a=1;export{a as default};").contains("ES module"));
    assert!(refused("plugin.js", "import { a } from './a.js';").contains("ES module"));
    assert!(refused("plugin.json", "[]").contains("not a JSON object"));
    assert!(refused("plugin.json", r#"{"width": 10}"#).contains("ACORN sets `width`"));
    assert!(refused("plugin.json", r#"{"plugins": ["alert(1)"]}"#).contains("global names"));
    assert!(refused("plugin.json", r#"{"plugins": ["RevealA", "default"]}"#).contains("global names"));
    assert!(refused("plugin.js", &"a".repeat(MAX_PLUGIN_BYTES + 1)).contains("over the"));
}
#[test]
fn test_modules_are_told_by_their_code_and_not_by_what_they_say() {
    let classic = [
        "/* important: export the slides */ window.RevealA = {};",
        "/*\nUsage:\nimport Foo from 'reveal-foo';\nexport default {};\n*/\nwindow.Foo = {};",
        "// Usage:; import Foo from 'reveal-foo';\nwindow.Foo = {};",
        "var a = \"x;import Foo from 'foo'\"; var b = 'it\\'s;export default a';",
        "var a = `\nimport Foo from '${b({ c: `}` })}';\nexport default a;`;",
        "var a = /[/\"];/.test(b) ? 1 / 2 : /';export {/;",
        "import('./a.js'); var important = 1;",
    ];
    classic.iter().for_each(|script| assert!(!is_module(script), "{script}"));
    let modules = [
        "/* A plugin */ export default {};",
        "var a=/[\"/]/g,b=1/2;export{a as default};",
        "var a=`${`\"`}`;export default a",
        "var a=function(){return/'/}\nexport { a };",
        "// It's a plugin\nimport { a } from './a.js';",
        "import './a.js';",
    ];
    modules.iter().for_each(|script| assert!(is_module(script), "{script}"));
}
#[test]
fn test_plugins_leave_the_topic_bar_out_unless_it_is_asked_for() {
    let left: Vec<Plugin> = Plugin::iter().filter(|plugin| !Plugins::default().builtin.contains(plugin)).collect();
    assert_eq!(left, [Plugin::Simplemenu]);
}
#[test]
fn test_scripts_and_settings_cannot_end_their_element() {
    assert_eq!(inert("a('</SCRIPT><!-- <b é </scrip');"), "a('<\\/SCRIPT><\\!-- <b é </scrip');");
    let files = [("a.json", r#"{"menu": {"title": "</script><script>alert(1)"}}"#)];
    let plugins = Plugins {
        extension: Extension::supplied(&files).unwrap(),
        ..Plugins::none()
    };
    assert!(!plugins.start(&[]).contains("</script"));
}
#[test]
fn test_settings_of_a_built_in_plugin_keep_their_other_values() {
    let plugins = Plugins {
        extension: Extension::supplied(&[("menu.json", r#"{"menu": {"side": "right", "numbers": false}, "slideNumber": false}"#)]).unwrap(),
        ..Plugins::none()
    };
    let start = plugins.start(&[]);
    assert!(start.contains(r#""numbers":false"#) && start.contains(r#""side":"right""#));
    assert!(start.contains(r#""loadIcons":false"#), "an unchanged setting stays");
    assert!(start.contains(r#""slideNumber":false"#));
}
