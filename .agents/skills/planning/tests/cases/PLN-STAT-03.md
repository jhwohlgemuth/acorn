# PLN-STAT-03

## valid: ready plan with a ready phase


## valid: in-progress wins over ready

### .wiki/features/example.md

~~~replace
- Status: ready
=>
- Status: in-progress
~~~
### .wiki/features/example.md

~~~replace
status: ready
=>
status: in-progress
~~~
### .wiki/coordination.md

~~~replace
status: ready
=>
status: in-progress
~~~
### .wiki/features/example.md

~~~append

## EX-03 — Extra outcome

- Status: ready
- Budget: 2 active hours maximum
- Prerequisites: none
- Exact write set: `extra-3.txt`
- Primary integration lock: none
- Outcome: Produce extra 3.
- Focused validation: `true`
- Handoff: Record extra 3.

~~~

## valid: blocked wins over waiting when nothing is ready

### .wiki/features/example.md

~~~replace
- Status: ready
=>
- Status: blocked
~~~
### .wiki/features/example.md

~~~replace
- Status: planned
- Budget: 3
=>
- Status: waiting-on-validation
- Budget: 3
~~~
### .wiki/features/example.md

~~~replace
status: ready
=>
status: blocked
~~~
### .wiki/coordination.md

~~~replace
status: ready
=>
status: blocked
~~~
### .wiki/index.md

~~~replace
EX-01 (ready)
=>
EX-01 (blocked)
~~~

## valid: waiting when only waiting and planned phases remain

### .wiki/features/example.md

~~~replace
- Status: ready
=>
- Status: waiting-on-validation
~~~
### .wiki/features/example.md

~~~replace
status: ready
=>
status: waiting-on-validation
~~~
### .wiki/coordination.md

~~~replace
status: ready
=>
status: waiting-on-validation
~~~

## valid: planned when every phase is planned

### .wiki/features/example.md

~~~replace
- Status: ready
=>
- Status: planned
~~~
### .wiki/features/example.md

~~~replace
status: ready
=>
status: planned
~~~
### .wiki/coordination.md

~~~replace
status: ready
=>
status: planned
~~~

## invalid: plan declares planned while a phase is ready

### .wiki/features/example.md

~~~replace
status: ready
=>
status: planned
~~~

## invalid: plan declares in-progress with no in-progress phase

### .wiki/features/example.md

~~~replace
status: ready
=>
status: in-progress
~~~

## invalid: plan declares ready while a phase is in progress

### .wiki/features/example.md

~~~replace
- Status: ready
=>
- Status: in-progress
~~~
