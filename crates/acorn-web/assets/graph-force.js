// DOM-free, bounded force simulation. Alpha cooling, velocity damping, predicted
// link positions and degree bias follow https://d3js.org/d3-force principles.
// Small diagrams use exact pairwise forces; larger ones approximate repulsion with a
// Barnes–Hut quadtree and find collisions through a uniform grid, so a tick stays near O(n log n).
const ALPHA_DECAY = 0.025;
const ALPHA_MIN = 0.005;
const APPROXIMATE_ABOVE = 200;
const CENTER = 400;
const LINK_DISTANCE = 95;
const MIN_SEPARATION = 54;
const REPULSION = 210;
const RING_GAP = 150;
const RING_MIN = 190;
const RING_PULL = 0.5;
const THETA_SQUARED = 0.81;
const TREE_DEPTH = 24;
const VELOCITY_RETAINED = 0.6;

function collide(nodes, pinned, crossing, separation) {
    const count = nodes.length;
    if (count <= APPROXIMATE_ABOVE) {
        for (let i = 0; i < count; i += 1) {
            for (let j = i + 1; j < count; j += 1) separate(nodes[i], nodes[j], i * count + j, pinned, crossing, separation);
        }
    } else {
        // Only pairs closer than the minimum separation interact, so each node checks its own and adjacent grid cells.
        const cells = new Map();
        const key = (column, row) => column + ',' + row;
        const place = nodes.map((node, index) => {
            const column = Math.floor((node.x + node.vx) / separation);
            const row = Math.floor((node.y + node.vy) / separation);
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
                        if (j > i) separate(nodes[i], nodes[j], i * count + j, pinned, crossing, separation);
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
export function createForceLayout(nodes, edges, { settled = false, spread = 1 } = {}) {
    const metrics = scaled(spread);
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
    const plan = ringPlan(groups, metrics);
    const componentOf = new Map(groups.flatMap((members, index) => members.map(node => [node, index])));
    let alpha = settled ? 0 : 1;
    return {
        get settled() { return alpha < ALPHA_MIN; },
        reheat() { alpha = Math.max(alpha, 0.32); },
        reset() { alpha = 1; for (const node of nodes) { node.x = node.initialX; node.y = node.initialY; node.vx = 0; node.vy = 0; } },
        tick(pinned = null) {
            alpha += ((pinned ? 0.08 : 0) - alpha) * ALPHA_DECAY;
            repel(nodes, alpha, metrics.repulsion);
            linkForce(springs, alpha, metrics.link);
            separateComponents(plan, alpha, metrics.ringMin);
            // Separate components pass through each other while hot so none is trapped inside another.
            collide(nodes, pinned, (a, b) => componentOf.get(a) === componentOf.get(b) ? 1 : 1 - alpha, metrics.separation);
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

function linkForce(links, alpha, length) {
    for (const { source, target, bias, strength } of links) {
        const { x, y, distance } = displacement(
            { x: source.x + source.vx, y: source.y + source.vy },
            { x: target.x + target.vx, y: target.y + target.vy }, 1);
        const force = (distance - length) / distance * alpha * strength;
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

function repel(nodes, alpha, repulsion) {
    const count = nodes.length;
    if (count <= APPROXIMATE_ABOVE) {
        for (let i = 0; i < count; i += 1) {
            for (let j = i + 1; j < count; j += 1) {
                const a = nodes[i];
                const b = nodes[j];
                const { x, y, distance } = displacement(a, b, i * count + j);
                const strength = alpha * repulsion / (distance * Math.max(12, distance));
                a.vx -= x * strength;
                a.vy -= y * strength;
                b.vx += x * strength;
                b.vy += y * strength;
            }
        }
    } else {
        const tree = quadtree(nodes);
        for (let i = 0; i < count; i += 1) repelFrom(tree, nodes[i], i, count, alpha, repulsion);
    }
}

// Accumulate repulsion on one node, treating a distant cell as one body at its center of mass.
function repelFrom(cell, node, index, count, alpha, repulsion) {
    if (cell.mass === 0) return;
    if (cell.children) {
        const x = cell.cx - node.x;
        const y = cell.cy - node.y;
        const squared = x * x + y * y;
        if (cell.size * cell.size < THETA_SQUARED * squared) {
            const distance = Math.sqrt(squared);
            const strength = alpha * repulsion * cell.mass / (distance * Math.max(12, distance));
            node.vx -= x * strength;
            node.vy -= y * strength;
        } else {
            for (const child of cell.children) repelFrom(child, node, index, count, alpha, repulsion);
        }
    } else {
        for (const other of cell.bodies) {
            if (other.index !== index) {
                // Match the pairwise direction so coincident nodes still separate deterministically.
                const forward = index < other.index;
                const { x, y, distance } = forward
                    ? displacement(node, other.node, index * count + other.index)
                    : displacement(other.node, node, other.index * count + index);
                const strength = alpha * repulsion / (distance * Math.max(12, distance)) * (forward ? 1 : -1);
                node.vx -= x * strength;
                node.vy -= y * strength;
            }
        }
    }
}

// Distances grow linearly with `spread`; repulsion grows with its square so springs and repulsion still balance at the larger scale.
function scaled(spread) {
    return {
        link: LINK_DISTANCE * spread,
        repulsion: REPULSION * spread * spread,
        ringGap: RING_GAP * spread,
        ringMin: RING_MIN * spread,
        separation: MIN_SEPARATION * spread,
    };
}

// Push one overlapping pair apart along their predicted positions; `index` orders coincident pairs.
function separate(a, b, index, pinned, crossing, separation) {
    const { x, y, distance } = displacement({ x: a.x + a.vx, y: a.y + a.vy }, { x: b.x + b.vx, y: b.y + b.vy }, index);
    if (distance < separation) {
        const force = (separation - distance) / distance * 0.8 * crossing(a, b);
        const shareA = b === pinned ? 1 : 0.5;
        const shareB = a === pinned ? 1 : 0.5;
        if (a !== pinned) { a.vx -= x * force * shareA; a.vy -= y * force * shareA; }
        if (b !== pinned) { b.vx += x * force * shareB; b.vy += y * force * shareB; }
    }
}

// Plans satellite slots once from component sizes, so ring membership cannot jump while the layout settles.
// Satellites (largest first) fill concentric rings, each starting one ring gap beyond the last, so a crowded
// periphery grows outward instead of widening the gap around the main component.
function ringPlan(groups, { link, ringGap, ringMin, separation }) {
    const central = groups[0] && (groups[0].length > 1 || groups.length === 1) ? groups[0] : [];
    const satellites = central.length ? groups.slice(1) : groups;
    const extent = members => members.length > 1 ? link / 2 * Math.sqrt(members.length - 1) : 0;
    const span = members => Math.max(separation + 6, extent(members) * 2 + 24);
    const slots = [];
    let inner = ringGap;
    let first = 0;
    let ring = 0;
    while (first < satellites.length) {
        const depth = extent(satellites[first]);
        const offset = inner + depth / 4;
        const capacity = 2 * Math.PI * Math.max(ringMin, extent(central) + offset);
        let last = first;
        let used = 0;
        while (last < satellites.length && (last === first || used + span(satellites[last]) <= capacity)) {
            used += span(satellites[last]);
            last += 1;
        }
        // Spread a partly filled ring evenly and stagger rings so neighbors do not line up radially.
        const stagger = ring * Math.PI * (3 - Math.sqrt(5));
        let arc = 0;
        for (let index = first; index < last; index += 1) {
            const share = span(satellites[index]) / used * 2 * Math.PI;
            slots.push({ group: satellites[index], angle: stagger + arc + share / 2, offset });
            arc += share;
        }
        inner = offset + depth + ringGap;
        first = last;
        ring += 1;
    }
    return { central, slots };
}

function separateComponents({ central, slots }, alpha, ringMin) {
    const core = central.length ? geometry(central) : { radius: 0 };
    const targets = [...(central.length ? [{ group: central, shape: core, x: CENTER, y: CENTER }] : []),
        ...slots.map(({ group, angle, offset }) => {
            const radius = Math.max(ringMin, core.radius + offset);
            return { group, shape: geometry(group), x: CENTER + Math.cos(angle) * radius, y: CENTER + Math.sin(angle) * radius };
        })];
    for (const { group, shape, x, y } of targets) {
        for (const node of group) {
            // Translate a component together so its internal springs retain their shape.
            node.vx += ((x - shape.x) * RING_PULL + (shape.x - node.x) * 0.006) * alpha;
            node.vy += ((y - shape.y) * RING_PULL + (shape.y - node.y) * 0.006) * alpha;
        }
    }
}
