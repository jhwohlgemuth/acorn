// DOM-free, bounded force simulation. Alpha cooling, velocity damping, predicted
// link positions and degree bias follow https://d3js.org/d3-force principles.
// Pairwise forces are intentional: the caller caps the diagram at 80 nodes.
const ALPHA_DECAY = 0.025;
const ALPHA_MIN = 0.005;
const CENTER = 400;
const LINK_DISTANCE = 110;
const MIN_SEPARATION = 54;
const VELOCITY_RETAINED = 0.6;

function collide(nodes, pinned) {
    for (let i = 0; i < nodes.length; i += 1) {
        for (let j = i + 1; j < nodes.length; j += 1) {
            const a = nodes[i];
            const b = nodes[j];
            const { x, y, distance } = displacement(
                { x: a.x + a.vx, y: a.y + a.vy },
                { x: b.x + b.vx, y: b.y + b.vy }, i * nodes.length + j);
            if (distance < MIN_SEPARATION) {
                const force = (MIN_SEPARATION - distance) / distance * 0.8;
                const shareA = b === pinned ? 1 : 0.5;
                const shareB = a === pinned ? 1 : 0.5;
                if (a !== pinned) { a.vx -= x * force * shareA; a.vy -= y * force * shareA; }
                if (b !== pinned) { b.vx += x * force * shareB; b.vy += y * force * shareB; }
            }
        }
    }
}

function components(nodes, links) {
    const neighbors = new Map(nodes.map(node => [node, new Set()]));
    for (const { source, target } of links) {
        neighbors.get(source).add(target);
        neighbors.get(target).add(source);
    }
    const unseen = new Set([...nodes].sort((a, b) => a.id < b.id ? -1 : a.id > b.id ? 1 : 0));
    const groups = [];
    for (const seed of unseen) {
        const members = [seed];
        unseen.delete(seed);
        for (const node of members) {
            for (const neighbor of neighbors.get(node)) {
                if (unseen.delete(neighbor)) members.push(neighbor);
            }
        }
        groups.push(members);
    }
    return groups.sort((a, b) => b.length - a.length || (a[0].id < b[0].id ? -1 : 1));
}

/** Owns cooling and geometry only; the caller owns animation, rendering and drag coordinates. */
export function createForceLayout(nodes, edges, { settled = false } = {}) {
    const nodeSet = new Set(nodes);
    const unique = new Map();
    for (const { source, target } of edges) {
        if (source !== target && nodeSet.has(source) && nodeSet.has(target)) {
            unique.set(JSON.stringify([source.id, target.id].sort()), { source, target });
        }
    }
    const links = [...unique.values()];
    const degree = new Map(nodes.map(node => [node, 0]));
    for (const { source, target } of links) {
        degree.set(source, degree.get(source) + 1);
        degree.set(target, degree.get(target) + 1);
    }
    const springs = links.map(link => ({ ...link,
        bias: degree.get(link.source) / (degree.get(link.source) + degree.get(link.target)),
        strength: 0.7 / Math.min(degree.get(link.source), degree.get(link.target)),
    }));
    const groups = components(nodes, links);
    let alpha = settled ? 0 : 1;
    return {
        get settled() { return alpha < ALPHA_MIN; },
        reheat() { alpha = Math.max(alpha, 0.32); },
        reset() { alpha = 1; for (const node of nodes) { node.x = node.initialX; node.y = node.initialY; node.vx = 0; node.vy = 0; } },
        tick(pinned = null) {
            alpha += ((pinned ? 0.08 : 0) - alpha) * ALPHA_DECAY;
            repel(nodes, alpha);
            linkForce(springs, alpha);
            separateComponents(groups, alpha);
            collide(nodes, pinned);
            for (const node of nodes) {
                node.vx = node === pinned ? 0 : node.vx * VELOCITY_RETAINED;
                node.vy = node === pinned ? 0 : node.vy * VELOCITY_RETAINED;
                node.x += node.vx;
                node.y += node.vy;
            }
        },
    };
}

// Deterministic directions also separate coincident nodes without random jitter.
function displacement(a, b, index) {
    const x = b.x - a.x;
    const y = b.y - a.y;
    const distance = Math.hypot(x, y);
    const angle = index * Math.PI * (3 - Math.sqrt(5));
    return distance > 0.001 ? { x, y, distance } : { x: Math.cos(angle) * 0.01, y: Math.sin(angle) * 0.01, distance: 0.01 };
}

function geometry(members) {
    const x = members.reduce((sum, node) => sum + node.x, 0) / members.length;
    const y = members.reduce((sum, node) => sum + node.y, 0) / members.length;
    const radius = Math.max(0, ...members.map(node => Math.hypot(node.x - x, node.y - y)));
    return { x, y, radius };
}

function linkForce(links, alpha) {
    for (const { source, target, bias, strength } of links) {
        const { x, y, distance } = displacement(
            { x: source.x + source.vx, y: source.y + source.vy },
            { x: target.x + target.vx, y: target.y + target.vy }, 1);
        const force = (distance - LINK_DISTANCE) / distance * alpha * strength;
        source.vx += x * force * (1 - bias);
        source.vy += y * force * (1 - bias);
        target.vx -= x * force * bias;
        target.vy -= y * force * bias;
    }
}

function repel(nodes, alpha) {
    for (let i = 0; i < nodes.length; i += 1) {
        for (let j = i + 1; j < nodes.length; j += 1) {
            const a = nodes[i];
            const b = nodes[j];
            const { x, y, distance } = displacement(a, b, i * nodes.length + j);
            const strength = alpha * 260 / (distance * Math.max(12, distance));
            a.vx -= x * strength;
            a.vy -= y * strength;
            b.vx += x * strength;
            b.vy += y * strength;
        }
    }
}

function separateComponents(groups, alpha) {
    const central = groups[0] && (groups[0].length > 1 || groups.length === 1) ? groups[0] : [];
    const satellites = central.length ? groups.slice(1) : groups;
    const core = central.length ? geometry(central) : { radius: 0 };
    const shapes = satellites.map(geometry);
    const spans = shapes.map(shape => Math.max(70, shape.radius * 2 + 80));
    const perimeter = spans.reduce((sum, span) => sum + span, 0);
    let arc = 0;
    for (let index = 0; index < groups.length; index += 1) {
        const group = groups[index];
        const shape = geometry(group);
        const satellite = group !== central;
        const slot = central.length ? index - 1 : index;
        const radius = satellite ? Math.max(230, core.radius + shape.radius + 110, perimeter / (2 * Math.PI)) : 0;
        const angle = satellite ? (arc + spans[slot] / 2) / perimeter * 2 * Math.PI : 0;
        const x = CENTER + Math.cos(angle) * radius;
        const y = CENTER + Math.sin(angle) * radius;
        for (const node of group) {
            // Translate a component together so its internal springs retain their shape.
            node.vx += ((x - shape.x) * 0.09 + (shape.x - node.x) * 0.006) * alpha;
            node.vy += ((y - shape.y) * 0.09 + (shape.y - node.y) * 0.006) * alpha;
        }
        if (satellite) arc += spans[slot];
    }
}
