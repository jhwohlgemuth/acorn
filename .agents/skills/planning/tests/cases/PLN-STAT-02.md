# PLN-STAT-02

## valid: waiting-on-validation is a phase status

### .wiki/features/example.md

~~~replace
- Status: planned
- Budget: 3
=>
- Status: waiting-on-validation
- Budget: 3
~~~

## invalid: proposed is not a phase status

### .wiki/features/example.md

~~~replace
- Status: planned
- Budget: 3
=>
- Status: proposed
- Budget: 3
~~~

## invalid: done is not a phase status

### .wiki/features/example.md

~~~replace
- Status: ready
=>
- Status: complete
~~~
