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
from rdflib.namespace import DCTERMS, PROV, XSD
from rdflib import OWL, RDF, RDFS, SH, Graph, Literal, Namespace, URIRef

ROOT = Path(__file__).resolve().parents[2]
ASSETS = ROOT / "docs/src/_assets/ontology"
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


def evaluate(ontology):
    from ontology_eval import evaluate as run_evaluation

    run_evaluation(ontology, ASSETS, RADS)


def fixture(ontology):
    return ontology + Graph().parse(ASSETS / "rads-entailment-fixture.ttl")


def infer(graph):
    DeductiveClosure(OWLRL_Semantics).expand(graph)
    errors = list(graph.objects(None, ERRNS.error))
    require(not errors, f"OWL 2 RL inconsistencies: {errors}")


def view(ontology):
    """Print the query surface with inverse pairs shown once."""
    shapes = Graph().parse(ASSETS / "rads-shapes.ttl")
    vocabulary = set(shapes.objects(RADS.ControlledVocabularyShape, SH.targetClass))
    classes = set(ontology.subjects(RDF.type, OWL.Class))
    inverse = set(ontology.objects(None, OWL.inverseOf))
    for title, group in (("Domain", classes - vocabulary), ("Controlled values", vocabulary)):
        print(title)
        for term in sorted(group):
            if term.startswith(RADS):
                if term in vocabulary:
                    fields = sorted(ontology.subjects(RDF.type, term))
                else:
                    fields = sorted(p for p in ontology.subjects(RDFS.domain, term) if p not in inverse)
                print(f"  {term[len(RADS):]}: " + ", ".join(p[len(RADS):] for p in fields))
    generic = sorted(p for p in ontology.subjects(RDF.type, OWL.ObjectProperty)
                     if p.startswith(RADS) and p not in inverse and not ontology.value(p, RDFS.domain))
    print("General properties: " + ", ".join(p[len(RADS):] for p in generic))
    print("Property chains")
    for prop, head in sorted(ontology.subject_objects(OWL.propertyChainAxiom)):
        path = " / ".join(step[len(RADS):] for step in ontology.items(head))
        print(f"  {path} -> {prop[len(RADS):]}")


def projection(ontology):
    """Exercise the native serializer and reference semantics together."""
    example = subprocess.run(
        ["cargo", "run", "--locked", "--quiet", "-p", "acorn-schema", "--example", "rads_ontology"],
        cwd=ROOT, stdout=subprocess.PIPE, check=True,
    )
    asserted = Graph().parse(data=example.stdout, format="nt")
    terms = {t for _, p, o in asserted for t in (p, o) if isinstance(t, URIRef) and t.startswith(RADS)}
    require(terms <= set(ontology.subjects(RDF.type, None)), "Undeclared term in Rust export")
    require(b"example.json" not in example.stdout, "Source path leaked")
    require(b"W1234567890" not in example.stdout, "Discovery lookup leaked")
    require(not list(asserted.triples((None, RADS.activityDiscoveryEvidence, None))), "Evidence shortcut asserted")
    graph = ontology + asserted
    infer(graph)
    shapes = Graph().parse(ASSETS / "rads-shapes.ttl")
    conforms, _, report = validate(graph, shacl_graph=shapes)
    require(conforms, report)
    query = """
        PREFIX rads: <https://acorn.ornl.gov/ontology/rads/>
        ASK {
            ?activity rads:hasActivityPID ?project ; rads:produces ?work ; rads:producedOutputPID ?doi .
            ?activity rads:activityDiscoveryEvidence ?lookup ; rads:hasEvent ?event .
            ?lookup rads:discoveryForEvent ?event ; rads:evidence_provider "openalex" ;
                    rads:evidence_discoveredAt ?discovered .
            ?event rads:event_timestamp ?occurred .
            FILTER (?occurred < ?discovered)
            FILTER NOT EXISTS { ?lookup rads:hasPersistentIdentifier ?identifier }
            ?work rads:creatorPID ?author ; rads:attributedToAward ?award .
            ?award rads:awardedBy/rads:hasAgentPID/rads:pid_scheme "ROR" .
            ?project rads:pid_scheme "RAiD" .
            ?doi rads:pid_scheme "DOI" .
            ?author rads:pid_scheme "ORCID" .
            FILTER NOT EXISTS { ?activity rads:hasPersistentIdentifier ?doi }
            FILTER NOT EXISTS { ?work rads:outputFunding ?award }
        }
    """
    require(not asserted.query(query).askAnswer and graph.query(query).askAnswer, "Unexpected Rust entailments")
    print(f"PASS  Rust projection, {len(asserted)} assertions, OWL RL answers and SHACL")


def test(ontology):
    graph = fixture(ontology)
    query = (ASSETS / "rads-entailment-tests.sparql").read_text(encoding="utf-8")
    require(graph.query(query).askAnswer is False, "Expected ASK to fail before reasoning")
    infer(graph)
    require(graph.query(query).askAnswer is True, "RADS entailment ASK failed after reasoning")
    # These direct mappings are redundant only if the entire closure is unchanged.
    shortcuts = Graph()
    for name in ("Person", "Organization"):
        shortcuts.add((RADS[name], RDFS.subClassOf, PROV.Agent))
    for parent, children in (
        (PROV.agent, "involvesPerson involvesOrganization"),
        (DCTERMS.publisher, "publishedBy"),
        (PROV.used, "usesDataset usesSoftware usesModel executesIn"),
        (PROV.wasAttributedTo, "outputCreatedByPerson outputCreatedByOrganization"),
        (URIRef("https://schema.org/maintainer"), "resourceMaintainedBy"),
        (PROV.wasAssociatedWith, "eventReportedBy"),
        (DCTERMS.relation, "supportsStatement documentsOutput"),
    ):
        for name in children.split():
            shortcuts.add((RADS[name], RDFS.subPropertyOf, parent))
    require(not (shortcuts & ontology), "Redundant direct mappings reintroduced")
    baseline = fixture(ontology) + shortcuts
    infer(baseline)
    require(set(graph) == set(baseline), "Removing the 15 shortcuts changed the RL closure")
    # Recompute from source. A revoked lookup must not survive through another event.
    withdrawn = fixture(ontology)
    withdrawn.remove((EX.release, RADS.hasDiscoveryEvidence, EX.lookup))
    infer(withdrawn)
    require((EX.activity, RADS.activityDiscoveryEvidence, EX.lookup) not in withdrawn, "Stale discovery evidence")
    require((EX.activity, RADS.producedOutputPID, EX.doi) in withdrawn, "Lost unrelated output evidence")
    print("PASS  Entailment ASK changed from false to true with OWL 2 RL reasoning")


def validate_shapes(ontology):
    shapes = Graph().parse(ASSETS / "rads-shapes.ttl")
    graph = fixture(ontology)
    infer(graph)
    conforms, _, report = validate(graph, shacl_graph=shapes, meta_shacl=True)
    require(conforms, report)

    sparse = graph + Graph()
    sparse.remove((EX.award, RADS.award_title, None))
    sparse.remove((EX.output, RADS.output_outputId, None))
    strict, warnings, _ = validate(sparse, shacl_graph=shapes)
    authoring, _, report = validate(sparse, shacl_graph=shapes, allow_warnings=True)
    paths = set(warnings.objects(None, SH.resultPath))
    require(authoring and not strict and paths == {RADS.award_title, RADS.output_outputId}, report)

    # Introduce distinct violations after reasoning to isolate the SHACL constraints.
    graph.add((EX.activity, RADS.activity_status, Literal("unknown")))
    graph.add((EX.activity, RADS.hasActivityStatus, RADS.CompletedStatus))
    graph.add((EX.award, RADS.award_startDate, Literal("invalid")))
    graph.set((EX.creator, RADS.person_personId, Literal("  ")))
    graph.add((EX["investigator-participation"], RADS.involvesOrganization, EX.group))
    graph.set((EX["creator-participation"], RADS.hasParticipationRole, RADS.InvestigatorRole))
    graph.set((EX.dataset, RADS.hasDataOrigin, RADS.ActiveStatus))
    graph.remove((EX.workshop, RADS.hasEventState, None))
    graph.add((EX.laboratory, RADS.parentOrganization, EX.group))
    graph.add((EX.science, RADS.broaderSubject, EX["machine-learning"]))
    graph.add((EX["investigator-participation"], RADS.participation_endDate, Literal("2024-01-01T00:00:00Z", datatype=XSD.dateTime)))
    graph.set((EX.doi, RADS.pid_scheme, Literal("Unknown")))
    graph.set((EX.raid, RADS.pid_value, Literal("  ")))
    graph.add((EX.orcid, RADS.pid_value, Literal("duplicate")))
    graph.set((EX.output, RADS.output_outputId, Literal(" ")))
    graph.set((EX.release, RADS.hasEventOrigin, RADS.ManualEventOrigin))
    graph.set((EX.lookup, RADS.evidence_sourceKey, Literal("doi:10.0000/example")))
    graph.remove((EX.lookup, RADS.evidence_provider, None))
    graph.set((EX.lookup, RADS.evidence_discoveredAt, Literal("not an instant")))
    graph.add((EX.lookup, RADS.discoveryForEvent, EX.workshop))
    expected = {
        (EX.release, SH.HasValueConstraintComponent),
        (EX.lookup, SH.PatternConstraintComponent),
        (EX.lookup, SH.MinCountConstraintComponent),
        (EX.lookup, SH.DatatypeConstraintComponent),
        (EX.lookup, SH.MaxCountConstraintComponent),
        (EX.group, SH.SPARQLConstraintComponent),
        (EX.science, SH.SPARQLConstraintComponent),
        (EX["investigator-participation"], SH.LessThanOrEqualsConstraintComponent),
        (EX.doi, SH.InConstraintComponent),
        (EX.raid, SH.PatternConstraintComponent),
        (EX.orcid, SH.MaxCountConstraintComponent),
        (EX.output, SH.PatternConstraintComponent),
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
    tasks = {
        "check": check, "evaluate": evaluate, "migrate": migrate, "projection": projection,
        "test": test, "validate": validate_shapes, "view": view,
    }
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("task", choices=tasks)
    tasks[parser.parse_args().task](Graph().parse(ONTOLOGY, format="xml"))
