// DOM-free, bounded force simulation. Alpha cooling, velocity damping, predicted
// link positions and degree bias follow https://d3js.org/d3-force principles.
// Small diagrams use exact pairwise forces; larger ones approximate repulsion with a
// Barnes–Hut quadtree and find collisions through a uniform grid, so a tick stays near O(n log n).
const ALPHA_DECAY = 0.025;
const ALPHA_MIN = 0.005;
const APPROXIMATE_ABOVE = 200;
const CENTER = 400;
const LINK_DISTANCE = 110;
const MIN_SEPARATION = 54;
const REPULSION = 260;
const THETA_SQUARED = 0.81;
const TREE_DEPTH = 24;
const VELOCITY_RETAINED = 0.6;

function collide(nodes, pinned) {
    const count = nodes.length;
    if (count <= APPROXIMATE_ABOVE) {
        for (let i = 0; i < count; i += 1) {
            for (let j = i + 1; j < count; j += 1) separate(nodes[i], nodes[j], i * count + j, pinned);
        }
    } else {
        // Only pairs closer than MIN_SEPARATION interact, so each node checks its own and adjacent grid cells.
        const cells = new Map();
        const key = (column, row) => column + ',' + row;
        const place = nodes.map((node, index) => {
            const column = Math.floor((node.x + node.vx) / MIN_SEPARATION);
            const row = Math.floor((node.y + node.vy) / MIN_SEPARATION);
            const cell = key(column, row);
            if (!cells.has(cell)) cells.set(cell, []);
            cells.get(cell).push(index);
            return { column, row };
        });
        for (let i = 0; i < count; i += 1) {
            const { column, row } = place[i];
            for (let dx = -1; dx <= 1; dx += 1) {
                for (let dy = -1; dy <= 1; dy += 1) {
                    for (const j of cells.get(key(column + dx, row + dy)) ?? []) {
                        if (j > i) separate(nodes[i], nodes[j], i * count + j, pinned);
                    }
                }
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
    const radius = members.reduce((largest, node) => Math.max(largest, Math.hypot(node.x - x, node.y - y)), 0);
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

function quadtree(nodes) {
    let left = Infinity;
    let top = Infinity;
    let right = -Infinity;
    let bottom = -Infinity;
    for (const { x, y } of nodes) {
        left = Math.min(left, x);
        top = Math.min(top, y);
        right = Math.max(right, x);
        bottom = Math.max(bottom, y);
    }
    const cell = (x, y, size) => ({ x, y, size, mass: 0, cx: 0, cy: 0, children: null, bodies: [] });
    const insert = (target, body, depth) => {
        let current = target;
        let level = depth;
        while (current.children) {
            const half = current.size / 2;
            const quadrant = (body.node.x >= current.x + half ? 1 : 0) + (body.node.y >= current.y + half ? 2 : 0);
            current = current.children[quadrant];
            level += 1;
        }
        current.bodies.push(body);
        if (current.bodies.length > 1 && level < TREE_DEPTH) {
            const half = current.size / 2;
            current.children = [cell(current.x, current.y, half), cell(current.x + half, current.y, half), cell(current.x, current.y + half, half), cell(current.x + half, current.y + half, half)];
            const bodies = current.bodies;
            current.bodies = [];
            for (const moved of bodies) insert(current, moved, level);
        }
    };
    const weigh = target => {
        if (target.children) {
            for (const child of target.children) {
                weigh(child);
                target.mass += child.mass;
                target.cx += child.cx * child.mass;
                target.cy += child.cy * child.mass;
            }
        } else {
            for (const { node } of target.bodies) {
                target.mass += 1;
                target.cx += node.x;
                target.cy += node.y;
            }
        }
        if (target.mass > 0) {
            target.cx /= target.mass;
            target.cy /= target.mass;
        }
    };
    const root = cell(left, top, Math.max(right - left, bottom - top, 1) * 1.0001);
    nodes.forEach((node, index) => insert(root, { node, index }, 0));
    weigh(root);
    return root;
}

function repel(nodes, alpha) {
    const count = nodes.length;
    if (count <= APPROXIMATE_ABOVE) {
        for (let i = 0; i < count; i += 1) {
            for (let j = i + 1; j < count; j += 1) {
                const a = nodes[i];
                const b = nodes[j];
                const { x, y, distance } = displacement(a, b, i * count + j);
                const strength = alpha * REPULSION / (distance * Math.max(12, distance));
                a.vx -= x * strength;
                a.vy -= y * strength;
                b.vx += x * strength;
                b.vy += y * strength;
            }
        }
    } else {
        const tree = quadtree(nodes);
        for (let i = 0; i < count; i += 1) repelFrom(tree, nodes[i], i, count, alpha);
    }
}

// Accumulate repulsion on one node, treating a distant cell as one body at its center of mass.
function repelFrom(cell, node, index, count, alpha) {
    if (cell.mass === 0) return;
    if (cell.children) {
        const x = cell.cx - node.x;
        const y = cell.cy - node.y;
        const squared = x * x + y * y;
        if (cell.size * cell.size < THETA_SQUARED * squared) {
            const distance = Math.sqrt(squared);
            const strength = alpha * REPULSION * cell.mass / (distance * Math.max(12, distance));
            node.vx -= x * strength;
            node.vy -= y * strength;
        } else {
            for (const child of cell.children) repelFrom(child, node, index, count, alpha);
        }
    } else {
        for (const other of cell.bodies) {
            if (other.index !== index) {
                // Match the pairwise direction so coincident nodes still separate deterministically.
                const forward = index < other.index;
                const { x, y, distance } = forward
                    ? displacement(node, other.node, index * count + other.index)
                    : displacement(other.node, node, other.index * count + index);
                const strength = alpha * REPULSION / (distance * Math.max(12, distance)) * (forward ? 1 : -1);
                node.vx -= x * strength;
                node.vy -= y * strength;
            }
        }
    }
}

// Push one overlapping pair apart along their predicted positions; `index` orders coincident pairs.
function separate(a, b, index, pinned) {
    const { x, y, distance } = displacement({ x: a.x + a.vx, y: a.y + a.vy }, { x: b.x + b.vx, y: b.y + b.vy }, index);
    if (distance < MIN_SEPARATION) {
        const force = (MIN_SEPARATION - distance) / distance * 0.8;
        const shareA = b === pinned ? 1 : 0.5;
        const shareB = a === pinned ? 1 : 0.5;
        if (a !== pinned) { a.vx -= x * force * shareA; a.vy -= y * force * shareA; }
        if (b !== pinned) { b.vx += x * force * shareB; b.vy += y * force * shareB; }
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
