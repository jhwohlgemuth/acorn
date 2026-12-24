# PLN-DEP-05

## valid: a proposed plan is cited under another heading

### .wiki/features/example.md

~~~append

# Dependencies

None.

# Related proposals

- [Idea](idea.md) may change the same files.
~~~

## valid: a proposed plan may link to a proposed plan as a dependency

### .wiki/features/idea.md

~~~append

# Dependencies

- [Itself](idea.md)
~~~

## invalid: a dependency section links to a proposed plan

### .wiki/features/example.md

~~~append

# Boundaries and dependencies

- [Idea](idea.md) owns the shared tool.
~~~

## invalid: a nested prerequisites heading links to a proposed plan

### .wiki/features/example.md

~~~append

# Scope

## Prerequisites

- [Idea](idea.md#outcome)
~~~
