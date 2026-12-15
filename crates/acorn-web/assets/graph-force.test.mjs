import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createForceLayout } from './graph-force.js';

const distance = (a, b = { x: 400, y: 400 }) => Math.hypot(a.x - b.x, a.y - b.y);

function fixture(count, pairs, coincident = false, options = {}) {
    const nodes = Array.from({ length: count }, (_, index) => {
        const angle = index * Math.PI * (3 - Math.sqrt(5));
        const x = coincident ? 400 : 400 + Math.cos(angle) * 150;
        const y = coincident ? 400 : 400 + Math.sin(angle) * 150;
        return { id: `n${String(index).padStart(2, '0')}`, x, y, initialX: x, initialY: y, vx: 0, vy: 0 };
    });
    const edges = pairs.map(([a, b]) => ({ source: nodes[a], target: nodes[b] }));
    return { nodes, edges, layout: createForceLayout(nodes, edges, options) };
}
const positions = nodes => nodes.map(({ x, y }) => [x, y]);
function settle(layout) {
    let steps = 0;
    while (!layout.settled && steps < 600) { layout.tick(); steps += 1; }
    assert.ok(layout.settled, 'Simulation cools within a bounded number of steps');
}
test('coincident and wholly disconnected nodes separate without nonfinite coordinates', () => {
    for (const pairs of [[], Array.from({ length: 79 }, (_, i) => [i, i + 1])]) {
        const { nodes, layout } = fixture(80, pairs, true);
        settle(layout);
        for (let i = 0; i < nodes.length; i += 1) {
            assert.ok(Number.isFinite(nodes[i].x) && Number.isFinite(nodes[i].y));
            assert.ok(distance(nodes[i]) < 5000, 'The layout stays bounded');
            for (let j = i + 1; j < nodes.length; j += 1) assert.ok(distance(nodes[i], nodes[j]) > 49, 'Collision force keeps node markers apart');
        }
    }
});

test('disconnected clusters and isolated nodes settle outside the main component', () => {
    const { nodes, edges, layout } = fixture(14, [
        [0, 1], [0, 2], [0, 3], [0, 4], [0, 5], [0, 6], [0, 7],
        [8, 9], [9, 10],
    ]);
    settle(layout);
    const coreRadius = Math.max(...nodes.slice(0, 8).map(node => distance(node)));
    for (const node of nodes.slice(8)) assert.ok(distance(node) > coreRadius + 40, `Peripheral node ${node.id} clears the central component`);
    for (const edge of edges) assert.ok(distance(edge.source, edge.target) < 200, 'Peripheral placement preserves internal links');
    assert.ok(distance(nodes[0]) < 60, 'Main hub remains central');
});
test('many small components settle in a compact ring', () => {
    const { nodes, edges, layout } = fixture(60, Array.from({ length: 30 }, (_, i) => [2 * i, 2 * i + 1]));
    settle(layout);
    const ring = Math.max(...nodes.map(node => distance(node)));
    assert.ok(ring < 600, `Satellite ring stays compact (radius ${ring.toFixed(0)})`);
    for (const edge of edges) assert.ok(distance(edge.source, edge.target) < 120, 'Pairs keep their links short');
});
test('satellite rings start about 140 units outside the main component', () => {
    const spokes = Array.from({ length: 9 }, (_, i) => [0, i + 1]);
    const pairs = Array.from({ length: 25 }, (_, i) => [10 + 2 * i, 11 + 2 * i]);
    const { nodes, layout } = fixture(60, [...spokes, ...pairs]);
    settle(layout);
    const core = Math.max(...nodes.slice(0, 10).map(node => distance(node)));
    const ring = Math.min(...nodes.slice(10).map(node => distance(node)));
    assert.ok(ring - core > 110 && ring - core < 180, `Ring gap is near 140 (gap ${(ring - core).toFixed(0)})`);
});
test('drag pins remain fixed, release cools, and reset repeats the original layout', () => {
    const { nodes, layout } = fixture(8, [[0, 1], [0, 2], [0, 3], [4, 5]]);
    settle(layout);
    const original = positions(nodes);
    const pinned = nodes[0];
    pinned.x = 650; pinned.y = 220;
    layout.reheat();
    for (let i = 0; i < 300; i += 1) layout.tick(pinned);
    assert.equal(layout.settled, false, 'Dragging keeps the simulation warm');
    assert.deepEqual([pinned.x, pinned.y, pinned.vx, pinned.vy], [650, 220, 0, 0]);
    settle(layout);
    layout.reset();
    settle(layout);
    assert.deepEqual(positions(nodes), original);
});
test('empty, single-node and restored layouts remain usable', () => {
    for (const count of [0, 1]) {
        const { nodes, layout } = fixture(count, []);
        settle(layout);
        assert.ok(nodes.every(node => Number.isFinite(node.x) && Number.isFinite(node.y)));
    }
    const { nodes, edges } = fixture(3, [[0, 1]]);
    const initial = positions(nodes);
    const restored = createForceLayout(nodes, edges, { settled: true });
    assert.equal(restored.settled, true);
    assert.deepEqual(positions(nodes), initial, 'Restoring does not move saved positions');
    restored.reheat();
    settle(restored);
    assert.notDeepEqual(positions(nodes), initial);
});
test('large diagrams use approximate forces yet separate coincident and chained nodes', () => {
    for (const pairs of [[], Array.from({ length: 599 }, (_, i) => [i, i + 1])]) {
        const { nodes, layout } = fixture(600, pairs, true);
        settle(layout);
        let closest = Infinity;
        for (let i = 0; i < nodes.length; i += 1) {
            assert.ok(Number.isFinite(nodes[i].x) && Number.isFinite(nodes[i].y));
            assert.ok(distance(nodes[i]) < 50000, 'The layout stays bounded');
            for (let j = i + 1; j < nodes.length; j += 1) closest = Math.min(closest, distance(nodes[i], nodes[j]));
        }
        assert.ok(closest > 40, `Grid collision keeps node markers apart (closest ${closest.toFixed(1)})`);
    }
});
test('parallel relationships and self loops do not distort physical links', () => {
    const simple = fixture(4, [[0, 1], [1, 2]]);
    const repeated = fixture(4, [[0, 1], [1, 0], [0, 1], [1, 2], [0, 0]]);
    settle(simple.layout); settle(repeated.layout);
    assert.deepEqual(positions(simple.nodes), positions(repeated.nodes));
});
test('spread lengthens settled links in proportion', () => {
    const pairs = [[0, 1], [0, 2], [0, 3], [0, 4], [4, 5], [5, 6]];
    const mean = ({ edges }) => edges.reduce((sum, edge) => sum + distance(edge.source, edge.target), 0) / edges.length;
    const base = fixture(8, pairs);
    const wide = fixture(8, pairs, false, { spread: 1.2 });
    settle(base.layout); settle(wide.layout);
    const ratio = mean(wide) / mean(base);
    assert.ok(ratio > 1.1 && ratio < 1.3, `Links lengthen about 20% (ratio ${ratio.toFixed(2)})`);
});
