import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

/** Dependency-free JSON Schema subset validator and cross-document checks shared by schema tests and build.mjs. */
const here = new URL("./", import.meta.url);
const readJson = async (url) => JSON.parse(await readFile(url, "utf8"));
export const schemas = {
  agent: await readJson(new URL("agent-manifest.schema.json", here)),
  component: await readJson(new URL("component.schema.json", here)),
  theme: await readJson(new URL("theme.schema.json", here)),
  tokens: await readJson(new URL("tokens.schema.json", here)),
};
export const SCHEMA_VERSION = "1.0.0";
export const declaredVersions = {
  agentManifest: schemas.agent.properties.schemaVersion.const,
  component: schemas.component.$defs.recipeSet.properties.schemaVersion.const,
  theme: schemas.theme.properties.schemaVersion.const,
  tokens: schemas.tokens.properties.schemaVersion.const,
};
export const ANNOTATIONS = new Set(["$schema", "$id", "$defs", "title", "description"]);
export const ASSERTIONS = new Set([
  "$ref",
  "type",
  "const",
  "enum",
  "pattern",
  "minLength",
  "minimum",
  "required",
  "properties",
  "additionalProperties",
  "items",
  "minItems",
  "uniqueItems",
  "oneOf",
]);

export const isObject = (value) =>
  typeof value === "object" && value !== null && !Array.isArray(value);
const typeMatches = (type, value) =>
  ({
    array: Array.isArray(value),
    boolean: typeof value === "boolean",
    integer: Number.isInteger(value),
    null: value === null,
    number: typeof value === "number",
    object: isObject(value),
    string: typeof value === "string",
  })[type];

export function resolve(root, ref) {
  assert.match(ref, /^#\/\$defs\/[A-Za-z]+$/, `unsupported $ref ${ref}`);
  const target = root.$defs[ref.slice("#/$defs/".length)];
  assert.ok(target, `unresolved $ref ${ref}`);
  return target;
}

/**
 * Validates `value` against the subset of JSON Schema 2020-12 used by these schemas; errors are `<pointer> <keyword>`.
 * A failed oneOf reports the errors of the branch with the fewest errors (first on ties), then `<pointer> oneOf`.
 */
export function validate(schema, value, root = schema, path = "") {
  const errors = [];
  for (const keyword of Object.keys(schema))
    assert.ok(
      ANNOTATIONS.has(keyword) || ASSERTIONS.has(keyword),
      `unsupported keyword ${keyword}`,
    );
  if (schema.$ref) errors.push(...validate(resolve(root, schema.$ref), value, root, path));
  if (schema.type && !typeMatches(schema.type, value)) return [...errors, `${path} type`];
  if ("const" in schema && JSON.stringify(schema.const) !== JSON.stringify(value))
    errors.push(`${path} const`);
  if (schema.enum && !schema.enum.includes(value)) errors.push(`${path} enum`);
  if (schema.pattern && typeof value === "string" && !new RegExp(schema.pattern, "u").test(value))
    errors.push(`${path} pattern`);
  if (
    schema.minLength !== undefined &&
    typeof value === "string" &&
    [...value].length < schema.minLength
  )
    errors.push(`${path} minLength`);
  if (schema.minimum !== undefined && typeof value === "number" && value < schema.minimum)
    errors.push(`${path} minimum`);
  if (isObject(value)) {
    for (const key of schema.required ?? [])
      if (!(key in value)) errors.push(`${path}/${key} required`);
    for (const [key, child] of Object.entries(value)) {
      const property =
        schema.properties && Object.hasOwn(schema.properties, key)
          ? schema.properties[key]
          : undefined;
      if (property) errors.push(...validate(property, child, root, `${path}/${key}`));
      else if (schema.additionalProperties === false)
        errors.push(`${path}/${key} additionalProperties`);
    }
  }
  if (Array.isArray(value)) {
    if (schema.minItems !== undefined && value.length < schema.minItems)
      errors.push(`${path} minItems`);
    if (
      schema.uniqueItems &&
      new Set(value.map((item) => JSON.stringify(item))).size !== value.length
    )
      errors.push(`${path} uniqueItems`);
    if (schema.items)
      value.forEach((item, index) =>
        errors.push(...validate(schema.items, item, root, `${path}/${index}`)),
      );
  }
  if (schema.oneOf) {
    const results = schema.oneOf.map((branch) => validate(branch, value, root, path));
    const closest = results.reduce((best, result) => (result.length < best.length ? result : best));
    if (results.filter((result) => result.length === 0).length !== 1)
      errors.push(...closest, `${path} oneOf`);
  }
  return errors;
}

export const validateDef = (schema, name, value) => validate(schema.$defs[name], value, schema);

export function duplicates(items, key, where) {
  const seen = new Set();
  const errors = [];
  for (const item of items ?? []) {
    const id = item[key];
    if (seen.has(id)) errors.push(`${where}: duplicate ${key} ${id}`);
    seen.add(id);
  }
  return errors;
}

/** Cross-document rules JSON Schema cannot express: unique IDs, resolvable references, focus states, and declared schema versions. */
export function semanticErrors({ agent, components, foundations, themes }) {
  const errors = [];
  const tokenIds = new Set(foundations?.tokens.map(({ id }) => id));
  const assetIds = new Set(foundations?.assets.map(({ id }) => id));
  const missing = (kind, id, where) => errors.push(`${where}: unknown ${kind} ${id}`);
  if (foundations) {
    errors.push(
      ...duplicates(foundations.tokens, "id", "tokens"),
      ...duplicates(foundations.tokens, "cssVariable", "tokens"),
    );
    errors.push(
      ...duplicates(foundations.assets, "id", "assets"),
      ...duplicates(foundations.assets, "path", "assets"),
    );
    errors.push(...duplicates(foundations.licenses, "id", "licenses"));
    const licenseIds = new Set(foundations.licenses.map(({ id }) => id));
    for (const asset of foundations.assets)
      if (!licenseIds.has(asset.license)) missing("license", asset.license, `asset ${asset.id}`);
  }
  if (themes) {
    errors.push(...duplicates(themes.themes, "id", "themes"));
    if (!themes.themes.some(({ id }) => id === themes.defaultTheme))
      missing("theme", themes.defaultTheme, "defaultTheme");
    for (const theme of themes.themes) {
      errors.push(
        ...duplicates(theme.tokens, "token", `theme ${theme.id}`),
        ...duplicates(theme.variants, "id", `theme ${theme.id} variants`),
      );
      const overrides = [...theme.tokens, ...theme.variants.flatMap(({ tokens }) => tokens)];
      if (foundations)
        for (const { token } of overrides)
          if (!tokenIds.has(token)) missing("token", token, `theme ${theme.id}`);
      if (foundations)
        for (const asset of theme.assets)
          if (!assetIds.has(asset)) missing("asset", asset, `theme ${theme.id}`);
    }
  }
  const legacy = components?.schemaVersion === 1;
  if (legacy) errors.push(...duplicates(components.components, "id", "components"));
  if (components && !legacy) {
    errors.push(
      ...duplicates(components.components, "id", "components"),
      ...duplicates(components.patterns, "id", "patterns"),
    );
    const componentIds = new Set(components.components.map(({ id }) => id));
    for (const component of components.components) {
      const where = `component ${component.id}`;
      errors.push(...duplicates(component.states, "id", `${where} states`));
      if (component.keyboard.focusable && !component.states.some(({ id }) => id === "focus"))
        errors.push(`${where}: missing state focus`);
      if (foundations)
        for (const token of component.tokens)
          if (!tokenIds.has(token)) missing("token", token, where);
      if (foundations)
        for (const asset of component.assets)
          if (!assetIds.has(asset)) missing("asset", asset, where);
    }
    for (const pattern of components.patterns)
      for (const id of pattern.components)
        if (!componentIds.has(id)) missing("component", id, `pattern ${pattern.id}`);
  }
  if (agent) {
    const { optionalVisualEffects, prohibited, recommendedStructure, requiredAccessibleBehavior } =
      agent.guidance;
    const rules = [
      ...recommendedStructure,
      ...requiredAccessibleBehavior,
      ...optionalVisualEffects,
      ...prohibited,
    ];
    errors.push(
      ...duplicates(rules, "id", "guidance"),
      ...duplicates(agent.inputs, "id", "inputs"),
    );
    for (const [name, version] of Object.entries(agent.schemas)) {
      const declared = declaredVersions[name];
      if (version !== declared)
        errors.push(`schemas.${name}: version ${version} is not ${declared}`);
    }
    const recipes = components && !legacy ? components : { components: [], patterns: [] };
    const known = {
      asset: assetIds,
      component: new Set(recipes.components.map(({ id }) => id)),
      pattern: new Set(recipes.patterns.map(({ id }) => id)),
      theme: new Set(themes?.themes.map(({ id }) => id)),
      token: tokenIds,
    };
    for (const rule of rules) {
      for (const target of rule.appliesTo.filter((value) => value !== "*")) {
        const [, kind, id, state] = target.match(/^([a-z]+):([a-z0-9-]+)(?:#([a-z0-9-]+))?$/);
        const component = recipes.components.find((candidate) => candidate.id === id);
        if (!known[kind].has(id)) missing(kind, id, `rule ${rule.id}`);
        else if (state && kind !== "component")
          errors.push(`rule ${rule.id}: state on ${kind} ${id}`);
        else if (state && !component.states.some((candidate) => candidate.id === state))
          errors.push(`rule ${rule.id}: missing state ${id}#${state}`);
      }
    }
  }
  return errors;
}

export const documentSchemas = {
  agent: schemas.agent,
  components: schemas.component,
  foundations: schemas.tokens,
  themes: schemas.theme,
};
export const validatePackage = (pkg) =>
  Object.entries(documentSchemas).flatMap(([name, schema]) =>
    validate(schema, pkg[name]).map((error) => `${name}${error}`),
  );
