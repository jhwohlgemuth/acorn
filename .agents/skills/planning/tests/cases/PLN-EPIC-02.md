# PLN-EPIC-02

## valid: an Epic has a valid code


## invalid: an Epic has no code

### .wiki/coordination.md

~~~replace
code: E-CO

=>

~~~

## invalid: an Epic code is malformed

### .wiki/coordination.md

~~~replace
code: E-CO
=>
code: EPIC-1
~~~

## invalid: an executable plan declares a code

### .wiki/features/example.md

~~~replace
title: Example
=>
title: Example
code: E-EX
~~~
