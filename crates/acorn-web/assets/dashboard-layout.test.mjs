import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import { runInNewContext } from "node:vm";

const script = await readFile(new URL("dashboard-layout.js", import.meta.url), "utf8");
const key = "acorn.dashboard.layout.v1";
const create = (storage) => {
    const context = { window: {}, JSON };
    runInNewContext(script, context);
    return context.createDashboardLayoutStorage(() => storage);
};
const values = () => {
    const data = new Map();
    return { data, storage: { getItem: (name) => data.get(name) ?? null, setItem: (name, value) => data.set(name, value), removeItem: (name) => data.delete(name) } };
};
const layoutOf = (length) => {
    const [start, end] = ['{"schema":2,"pad":"', '"}'];
    return `${start}${"x".repeat(length - start.length - end.length)}${end}`;
};

test("a layout is read back as saved and removed when cleared", () => {
    const { data, storage } = values();
    const layout = create(storage);
    assert.equal(layout.read(), null);
    assert.equal(layout.write('{"schema":2}'), true);
    assert.equal(create(storage).read(), '{"schema":2}');
    assert.equal(layout.clear(), true);
    assert.equal(data.size, 0);
});
test("corrupt and older layouts are replaced, newer ones are kept", () => {
    const { data, storage } = values();
    const layout = create(storage);
    for (const text of ["{", "[]", "null", '{"schema":1,"pages":{}}', '{"schema":2}']) {
        data.set(key, text);
        assert.equal(layout.write('{"schema":2,"pages":{}}'), true, text);
    }
    data.set(key, '{"schema":3}');
    assert.equal(layout.write('{"schema":2}'), false);
    assert.equal(layout.reset(), false);
    assert.equal(data.get(key), '{"schema":3}');
    data.set(key, `{"schema":3,"pad":"${"x".repeat(5000)}"}`);
    assert.equal(layout.write('{"schema":2}'), false, "a longer layout from a newer version is kept too");
    assert.equal(layout.clear(), true, "clearing saved settings removes it on purpose");
    assert.equal(data.size, 0);
    data.set(key, '{"schema":2}');
    assert.equal(layout.reset(), true);
    assert.equal(data.size, 0);
});
test("failed saves leave the prior layout intact", () => {
    const { data, storage } = values();
    data.set(key, '{"schema":2}');
    const quota = create({ ...storage, setItem() { throw Error("quota"); } });
    assert.equal(quota.write('{"schema":2,"pages":{}}'), false);
    assert.equal(data.get(key), '{"schema":2}');
    const denied = create({ getItem() { throw Error("denied"); }, setItem() { throw Error("denied"); }, removeItem() { throw Error("denied"); } });
    assert.equal(denied.read(), null);
    assert.equal(denied.write('{"schema":2}'), false);
    assert.equal(denied.reset(), false);
    assert.equal(denied.clear(), false);
});
test("reading and saving share one size limit", () => {
    const { data, storage } = values();
    const layout = create(storage);
    assert.equal(layout.write(layoutOf(4096)), true);
    assert.equal(layout.read()?.length, 4096);
    assert.equal(layout.write(layoutOf(4097)), false);
    assert.equal(layout.read()?.length, 4096, "a refused save keeps the saved layout");
    data.set(key, layoutOf(4097));
    assert.equal(layout.read(), null);
});
