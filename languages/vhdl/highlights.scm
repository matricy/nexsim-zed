; Highlight queries for jpt13653903/tree-sitter-vhdl mapped to Zed capture names.

(line_comment) @comment
(block_comment) @comment

(identifier) @variable

[
  "access"
  "after"
  "alias"
  "architecture"
  "array"
  "assert"
  "attribute"
  "begin"
  "block"
  "body"
  "buffer"
  "bus"
  "case"
  "component"
  "configuration"
  "constant"
  "context"
  "disconnect"
  "downto"
  "end"
  "entity"
  "exit"
  "file"
  "force"
  "function"
  "generate"
  "generic"
  "group"
  "guarded"
  "if"
  "impure"
  "inertial"
  "inout"
  "is"
  "label"
  "library"
  "linkage"
  "literal"
  "loop"
  "map"
  "new"
  "next"
  "of"
  "on"
  "out"
  "package"
  "parameter"
  "port"
  "postponed"
  "private"
  "procedure"
  "process"
  "property"
  "protected"
  "pure"
  "range"
  "record"
  "register"
  "reject"
  "release"
  "report"
  "return"
  "select"
  "sequence"
  "severity"
  "shared"
  "signal"
  "subtype"
  "then"
  "elsif"
  "to"
  "transport"
  "type"
  "unaffected"
  "units"
  "until"
  "use"
  "variable"
  "view"
  "vunit"
  "wait"
  "while"
  "with"
] @keyword

(parameter_specification "in" @keyword)
(timeout_clause "for" @keyword)
(mode "in" @keyword)
(force_mode "in" @keyword)
(for_loop "for" @keyword)
(block_configuration "for" @keyword)
(configuration_specification "for" @keyword)
(component_configuration "for" @keyword)
(end_for "for" @keyword)
(when_element "when" @keyword)
(case_generate_alternative "when" @keyword)
(else_statement "else" @keyword)
(else_generate "else" @keyword)
(when_expression "when" @keyword)
(else_expression "else" @keyword)
(else_waveform "else" @keyword)
(else_expression_or_unaffected "else" @keyword)

[
  (ALL)
  (OTHERS)
  "<>"
  (DEFAULT)
  (OPEN)
  "null"
] @constant

[
  (user_directive)
  (protect_directive)
  (warning_directive)
  (error_directive)
  (directive_body)
  (directive_error)
  (directive_protect)
  (directive_warning)
] @preproc

(if_conditional_analysis "if" @preproc)
(if_conditional_analysis "then" @preproc)
(elsif_conditional_analysis "elsif" @preproc)
(else_conditional_analysis "else" @preproc)
(end_conditional_analysis "end" @preproc)
(end_conditional_analysis "if" @preproc)
(directive_constant_builtin) @constant

[
  (condition_conversion)
  (relational_operator)
  (sign)
  (adding_operator)
  (exponentiate)
  (variable_assignment)
  (signal_assignment)
  "*"
  "/"
  ":"
  "=>"
] @operator

[
  (unary_operator)
  (logical_operator)
  (shift_operator)
  "mod"
  "not"
  "rem"
] @keyword

[
  "'"
  ","
  "."
  ";"
] @punctuation.delimiter

[
  "("
  ")"
  "["
  "]"
  "<<"
  ">>"
] @punctuation.bracket

"@" @punctuation.special

[
  (decimal_integer)
  (decimal_float)
  (string_literal_std_logic)
  (bit_string_value)
] @number

(bit_string_length) @number
(bit_string_base) @type.builtin

(based_literal
  (based_base) @type.builtin
  (based_integer) @number)

(based_literal
  (based_base) @type.builtin
  (based_float) @number)

(string_literal) @string
(character_literal) @string.special

(library_constant_std_logic) @constant
(library_constant) @constant
(library_constant_boolean) @boolean
(library_constant_character) @string.special
(library_constant_debug) @constant
(library_function) @function.builtin
(library_type) @type.builtin

(unit) @type.builtin
(library_constant_unit) @type.builtin

(label) @label

(generic_map_aspect
  "generic" @keyword
  "map" @keyword)

(port_map_aspect
  "port" @keyword
  "map" @keyword)

(selection
  (identifier) @property)

(_ view: (_) @type)
(_ type: (_) @type)
(_ library: (_) @type)
(_ package: (_) @type)
(_ entity: (_) @type)
(_ component: (_) @type)
(_ configuration: (_) @type)
(_ architecture: (_) @type)
(_ function: (_) @function)
(_ procedure: (_) @function)
(_ attribute: (_) @attribute)
(_ constant: (_) @constant)
(_ generic: (_) @variable.special)

(_ view: (name (_)) @type)
(_ type: (name (_)) @type)
(_ entity: (name (_)) @type)
(_ component: (name (_)) @type)
(_ configuration: (name (_)) @type)
