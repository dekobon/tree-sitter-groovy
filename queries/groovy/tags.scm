; Tag captures per SPECIFICATION.md §2.1.
;
; Tag-query convention (matches tree-sitter-tags / nvim-treesitter):
;   @definition.<kind>  — declaration site of a top-level symbol
;   @reference.<kind>   — call / instantiation reference
;   @name               — the identifier inside the tag, used to
;                         resolve the symbol name when emitting tags
;
; A method with a quoted name (`def "should fail"() { … }`), which is how
; Spock names its tests, is tagged with the name as written, quotes
; included.

; --- Definitions ----------------------------------------------------

(class_declaration
  name: (identifier) @name) @definition.class

(interface_declaration
  name: (identifier) @name) @definition.interface

(trait_declaration
  name: (identifier) @name) @definition.trait

(annotation_type_declaration
  name: (identifier) @name) @definition.interface

(enum_declaration
  name: (identifier) @name) @definition.enum

(record_declaration
  name: (identifier) @name) @definition.class

(method_declaration
  name: (identifier) @name) @definition.method

(method_declaration
  name: (quoted_identifier) @name) @definition.method

(constructor_declaration
  name: (identifier) @name) @definition.constructor

(compact_constructor_declaration
  name: (identifier) @name) @definition.constructor

(field_declaration
  (variable_declarator
    name: (identifier) @name)) @definition.field

(enum_constant
  name: (identifier) @name) @definition.constant

; --- References -----------------------------------------------------

; A call is tagged by the name of the method it calls: the callee
; itself, or the last name of a member access (`obj.m(x)`, `obj?.m(x)`,
; `obj??.m(x)`, `list*.m(x)`). Calling a method pointer calls the
; method it names, so `obj.&m(x)` is a call of `m`. A call through `.@`
; is not tagged: `obj.@f(x)` calls the closure held in the field `f`,
; not a method named `f`.
(method_invocation
  function: (identifier) @name) @reference.call

(method_invocation
  function: [
    (field_access field: (identifier) @name)
    (safe_navigation_expression property: (identifier) @name)
    (safe_chain_dot_expression property: (identifier) @name)
    (spread_dot_expression property: (identifier) @name)
    (method_pointer_expression method: (identifier) @name)
  ]) @reference.call

; A parenthesis-free call (`sh 'make'`, `def out = sh script: 'make'`,
; `obj?.m 'x'`) follows the same rules as `method_invocation`.
(command_chain
  receiver: (identifier) @name) @reference.call

(command_chain
  receiver: [
    (field_access field: (identifier) @name)
    (safe_navigation_expression property: (identifier) @name)
    (safe_chain_dot_expression property: (identifier) @name)
    (spread_dot_expression property: (identifier) @name)
    (method_pointer_expression method: (identifier) @name)
  ]) @reference.call

(object_creation_expression
  type: (type_identifier) @name) @reference.class

(object_creation_expression
  type: (generic_type
    base: (type_identifier) @name)) @reference.class

; `array_creation_expression` is not tagged, as in tree-sitter-java:
; `new Foo[3]` calls no constructor of `Foo`, so it is a use of the type
; like `Foo x` or `(Foo) x`, which are not tagged either. An element
; that is created, as in `new Foo[] { new Foo() }`, is tagged above.

(superclass (type_identifier) @name) @reference.class

(super_interfaces (type_identifier) @name) @reference.implementation

(extends_interfaces (type_identifier) @name) @reference.implementation

; A generic super type is tagged by its base, and a qualified one by
; its last segment: `implements Supplier<String>, a.b.Shaded`.
(superclass
  (generic_type base: (type_identifier) @name)) @reference.class

(superclass
  (qualified_type (type_identifier) @name .)) @reference.class

(superclass
  (generic_type
    base: (qualified_type (type_identifier) @name .))) @reference.class

(super_interfaces
  (generic_type base: (type_identifier) @name)) @reference.implementation

(super_interfaces
  (qualified_type (type_identifier) @name .)) @reference.implementation

(super_interfaces
  (generic_type
    base: (qualified_type (type_identifier) @name .))) @reference.implementation

(extends_interfaces
  (generic_type base: (type_identifier) @name)) @reference.implementation

(extends_interfaces
  (qualified_type (type_identifier) @name .)) @reference.implementation

(extends_interfaces
  (generic_type
    base: (qualified_type (type_identifier) @name .))) @reference.implementation
