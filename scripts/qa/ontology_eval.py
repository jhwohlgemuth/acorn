"""Optional offline extraction experiment. Nothing here writes to the ontology or a RAD."""

import json
import os
import shutil
import subprocess
import tempfile
from collections import Counter
from pathlib import Path

from rdflib import OWL, RDF, RDFS, Graph, URIRef

FIXTURES = Path(__file__).resolve().parents[2] / "tests/fixtures"
INPUTS = (
    "report/watershed-sensing/index.json",
    "report/materials-discovery/index.json",
    "report/grid-resilience/index.json",
    "schema/rads/valid.yaml",
    "schema/datacite/4.7/valid-4.7-deltas.json",
    "schema/logbook/whiteboard.json",
    "logbook/entries.json",
)


def extraction_view(ontology, shapes, namespace):
    """Scope the extractor's flat name space without changing the authoritative graph."""
    view = ontology + shapes
    declarations = {OWL.Class, OWL.DatatypeProperty, OWL.ObjectProperty}
    for subject, predicate, obj in ontology:
        # For example, rads:parentOrganization and schema:parentOrganization
        # otherwise collapse to one name and look like a self-subproperty.
        if predicate == RDF.type and obj in declarations and not subject.startswith(namespace):
            view.remove((subject, predicate, obj))
        if predicate in (RDFS.subClassOf, RDFS.subPropertyOf) and isinstance(obj, URIRef) and not obj.startswith(namespace):
            view.remove((subject, predicate, obj))
    return view


def check_schema(ontology, schema, namespace):
    """Compare IRIs and ordered paths, independent of the extractor's display names."""
    relations = {r["name"]: r["iri"] for r in schema["relation_types"]}
    classes = {c["iri"] for c in schema["entity_types"]}
    for kind, imported in ((OWL.Class, classes), (OWL.ObjectProperty, set(relations.values()))):
        missing = {str(s) for s in ontology.subjects(RDF.type, kind) if s.startswith(namespace)} - imported
        if missing:
            raise ValueError(f"Missing RADS terms: {sorted(missing)}")
    expected = {
        (str(prop), tuple(map(str, ontology.items(head))))
        for prop, head in ontology.subject_objects(OWL.propertyChainAxiom)
    }
    actual = {
        (relations[c["target"]], tuple(relations[p] for p in c["params"]["chain"]))
        for c in schema["constraints"] if c["kind"] == "property_chain"
    }
    if actual != expected:
        raise ValueError(f"Changed chain descriptors: {expected ^ actual}")
    print(f"PASS  All local classes, object properties and {len(expected)} ordered chain descriptors imported")


def check_discoveries(path, entities):
    """Match candidate values and verified locations to the accepted source entries."""
    if path.endswith(".yaml") or path.startswith("schema/datacite/"):
        return 0
    record = json.loads((FIXTURES / path).read_bytes())
    prefix = "/logbook" if "logbook" in record else ""
    entries = record.get("logbook", record)["entries"]
    expected = {
        f"{prefix}/entries/{i}/discovery": entry["discovery"]
        for i, entry in enumerate(entries) if entry.get("origin") == "discovered"
    }
    found = set()
    for entity in entities:
        values = entity["properties"]
        pointers = {p.get("pointer") for p in entity.get("provenance", []) if p.get("verified")}
        for root, discovery in expected.items():
            fields = ("provider", "source", "discoveredAt")
            if all(f"{root}/{k}" in pointers and values.get(k.lower()) == discovery[k] for k in fields):
                found.add(root)
    if found != expected.keys():
        raise ValueError(f"{path}: unmatched discovery fields at {sorted(expected.keys() - found)}")
    return len(found)


def evaluate(ontology, assets, namespace):
    """Report counts and proposal names only. No graph, evidence text or lookup values are saved."""
    executable = shutil.which(os.environ.get("ONTOLOGY_ANYTHING", "ontology-anything"))
    if not executable:
        raise SystemExit("Set ONTOLOGY_ANYTHING to the pinned executable described in README.md")
    executable = Path(executable).resolve()
    shapes = Graph().parse(assets / "rads-shapes.ttl")
    totals = Counter()
    with tempfile.TemporaryDirectory() as temp:
        def run(*args):
            proc = subprocess.run([executable, *args], cwd=temp, capture_output=True, timeout=120)
            if proc.returncode:
                raise SystemExit(f"Ontology Anything {args[0]} failed: {proc.stderr.decode(errors='replace')[:1000]}")
            return json.loads(proc.stdout)

        view = Path(temp) / "rads-extraction.ttl"
        extraction_view(ontology, shapes, namespace).serialize(view, format="turtle")
        check_schema(ontology, run("schema", view), namespace)
        print("Fixture | mode | entities | relations | held | proposed types")
        for path in INPUTS:
            for mode in ("strict", "hybrid", "open"):
                result = run("extract", FIXTURES / path, "--schema", view, "-m", mode, "--offline", "-f", "property_graph")
                proposed = result.get("proposed_extensions", {}).get("entity_types", [])
                counts = [len(result.get(key, [])) for key in ("entities", "relations", "held")]
                print(path, mode, *counts, ", ".join(sorted(item["name"] for item in proposed)), sep=" | ")
                for key, count in zip(("entities", "relations", "held"), counts):
                    totals[mode, key] += count
                if mode == "hybrid":
                    totals["lookups"] += check_discoveries(path, result.get("entities", []))
        for mode in ("strict", "hybrid", "open"):
            print("Total", mode, *(totals[mode, key] for key in ("entities", "relations", "held")), sep=" | ")
        if totals["lookups"] != 3:
            raise ValueError("Review the three discovery examples before changing the corpus")
        print("PASS  Verified all three discovery candidates against their source fields")
