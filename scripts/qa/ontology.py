# /// script
# requires-python = ">=3.11"
# dependencies = ["owlrl==7.6.2", "pyshacl==0.40.2", "rdflib==7.6.0"]
# ///
"""Run the RADS v1 conformance checks against the published documentation assets."""

import argparse
import hashlib
import shutil
import subprocess
import tempfile
import urllib.request
from pathlib import Path

from owlrl import DeductiveClosure, OWLRL_Semantics
from owlrl.Namespaces import ERRNS
from pyshacl import validate
from rdflib import OWL, RDF, RDFS, SH, Graph, Literal, Namespace, URIRef

ROOT = Path(__file__).resolve().parents[2]
ASSETS = ROOT / "docs/src/_assets"
ONTOLOGY = ASSETS / "rads.owl"
RADS = Namespace("https://acorn.ornl.gov/ontology/rads/")
EX = Namespace(RADS["example/"])
ROBOT_VERSION = "1.9.11"
ROBOT_SHA256 = "53cd275c8e4c0dad1fc2c1c34174876795cd7d6b6926e1444adcbb0cb3c7ab26"


def require(condition, message):
    if not condition:
        raise ValueError(message)


def verify_jar(path):
    with path.open("rb") as jar:
        digest = hashlib.file_digest(jar, "sha256").hexdigest()
    require(digest == ROBOT_SHA256, f"Unexpected SHA-256 for {path}: {digest}")


def robot_jar():
    path = ROOT / "target/ontology" / f"robot-{ROBOT_VERSION}.jar"
    if path.is_file():
        verify_jar(path)
    else:
        url = f"https://github.com/ontodev/robot/releases/download/v{ROBOT_VERSION}/robot.jar"
        print(f"Downloading ROBOT {ROBOT_VERSION} from {url}", flush=True)
        path.parent.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(dir=path.parent) as temp:
            download = Path(temp) / path.name
            with urllib.request.urlopen(url, timeout=90) as response, download.open("wb") as jar:
                shutil.copyfileobj(response, jar)
            verify_jar(download)
            download.replace(path)
    return path


def check(ontology):
    base = RADS[""]
    require(list(ontology.subjects(RDF.type, OWL.Ontology)) == [base], "Unexpected ontology IRI")
    require(not any(ontology.triples((None, OWL.imports, None))), "RADS must be self-contained")
    require(set(ontology.objects(base, OWL.versionInfo)) == {Literal("1.0.0")}, "Unexpected version")
    require(set(ontology.objects(base, OWL.versionIRI)) == {RADS["1"]}, "Unexpected version IRI")
    shapes = Graph().parse(ASSETS / "rads-shapes.ttl")
    examples = Graph().parse(ASSETS / "rads-entailment-fixture.ttl")
    references = {
        term
        for _, predicate, obj in shapes + examples
        for term in (predicate, obj)
        if isinstance(term, URIRef) and term.startswith(RADS) and not term.startswith(EX)
    }
    undeclared = references - set(ontology.subjects(RDF.type, None))
    require(not undeclared, f"Undeclared RADS terms in shapes or fixture: {sorted(undeclared)}")
    require(shutil.which("java"), "Install Java and put java on PATH for the OWL profile check")
    subprocess.run(
        ["java", "-jar", robot_jar(), "validate-profile", "--profile", "RL", "--input", ONTOLOGY],
        check=True,
    )
    print("PASS  RADS v1 metadata and OWL 2 RL profile")


def fixture(ontology):
    return ontology + Graph().parse(ASSETS / "rads-entailment-fixture.ttl")


def infer(graph):
    DeductiveClosure(OWLRL_Semantics).expand(graph)
    errors = list(graph.objects(None, ERRNS.error))
    require(not errors, f"OWL 2 RL inconsistencies: {errors}")


def test(ontology):
    graph = fixture(ontology)
    query = (ASSETS / "rads-entailment-tests.sparql").read_text(encoding="utf-8")
    require(graph.query(query).askAnswer is False, "Expected ASK to fail before reasoning")
    infer(graph)
    require(graph.query(query).askAnswer is True, "RADS entailment ASK failed after reasoning")
    print("PASS  Entailment ASK changed from false to true with OWL 2 RL reasoning")


def validate_shapes(ontology):
    shapes = Graph().parse(ASSETS / "rads-shapes.ttl")
    graph = fixture(ontology)
    infer(graph)
    conforms, _, report = validate(graph, shacl_graph=shapes, meta_shacl=True)
    require(conforms, report)

    # Introduce distinct violations after reasoning to isolate the SHACL constraints.
    graph.add((EX.activity, RADS.activity_status, Literal("unknown")))
    graph.add((EX.activity, RADS.hasActivityStatus, RADS.CompletedStatus))
    graph.add((EX.award, RADS.award_startDate, Literal("invalid")))
    graph.set((EX.creator, RADS.person_personId, Literal("  ")))
    graph.add((EX["investigator-participation"], RADS.involvesOrganization, EX.group))
    graph.set((EX["creator-participation"], RADS.hasParticipationRole, RADS.InvestigatorRole))
    graph.set((EX.dataset, RADS.hasDataOrigin, RADS.ActiveStatus))
    graph.remove((EX.workshop, RADS.hasEventState, None))
    expected = {
        (EX.activity, SH.InConstraintComponent),
        (EX.activity, SH.MaxCountConstraintComponent),
        (EX.award, SH.DatatypeConstraintComponent),
        (EX.creator, SH.PatternConstraintComponent),
        (EX["investigator-participation"], SH.XoneConstraintComponent),
        (EX["creator-participation"], SH.HasValueConstraintComponent),
        (EX.dataset, SH.InConstraintComponent),
        (EX.workshop, SH.MinCountConstraintComponent),
    }
    conforms, results, report = validate(graph, shacl_graph=shapes)
    violations = {
        (results.value(result, SH.focusNode), results.value(result, SH.sourceConstraintComponent))
        for result in results.subjects(RDF.type, SH.ValidationResult)
    }
    missing = expected - violations
    require(not conforms and not missing, f"Missing SHACL violations: {missing}\n{report}")
    print(f"PASS  SHACL shapes, inferred fixture and {len(expected)} negative cases")


def migrate(ontology):
    fields = {
        "activity_status": "hasActivityStatus",
        "activity_classification": "hasSecurityClassification",
        "organization_type": "hasOrganizationKind",
        "participation_role": "hasParticipationRole",
        "resource_category": "hasResourceType",
        "statement_kind": "hasStatementKind",
        "event_category": "hasEventCategory",
        "event_type": "hasEventType",
        "event_state": "hasEventState",
        "event_origin": "hasEventOrigin",
        "dataset_dataOrigin": "hasDataOrigin",
    }
    legacy = Graph()
    expected = set()
    for field, prop in fields.items():
        value_type = ontology.value(RADS[prop], RDFS.range, any=False)
        require(value_type is not None, f"Missing range for {prop}")
        for term in ontology.subjects(RDF.type, value_type):
            label = ontology.value(term, RDFS.label, any=False)
            require(label is not None, f"Missing label for {term}")
            subject = EX[f"{field}-{len(expected)}"]
            legacy.add((subject, RADS[field], Literal(str(label))))
            expected.add((subject, RADS[prop], term))
        legacy.add((EX.invalid, RADS[field], Literal("no-such-value")))
    require(len(expected) == 66, f"Expected 66 RADS v1 mappings, found {len(expected)}")
    query = (ASSETS / "rads-v1-migration.sparql").read_text(encoding="utf-8")
    mapped = legacy.query(query).graph
    actual = set(mapped)
    require(actual == expected, f"Missing mappings: {expected - actual}\nExtra mappings: {actual - expected}")
    require(set((legacy + mapped).query(query).graph) == expected, "Migration changed on second run")
    print("PASS  66 RADS v1 mappings, unknown values and repeat application")


if __name__ == "__main__":
    tasks = {"check": check, "test": test, "validate": validate_shapes, "migrate": migrate}
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("task", choices=tasks)
    tasks[parser.parse_args().task](Graph().parse(ONTOLOGY, format="xml"))
