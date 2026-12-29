// types.go defines the protocol extractor domain structs, diagnostic state, and base type maps.
package main

import (
	"fmt"
	"regexp"
	"strings"
)

// isGooglePkg reports whether a package is a Google standard package that should not be regenerated.
func isGooglePkg(pkg string) bool {
	return pkg == "google.protobuf" || pkg == "google.rpc"
}

// scalarTypes maps runtime scalar numbers to proto types.
var scalarTypes = map[int]string{
	1:  "double",
	2:  "float",
	3:  "int64",
	4:  "uint64",
	5:  "int32",
	6:  "fixed64",
	7:  "fixed32",
	8:  "bool",
	9:  "string",
	12: "bytes",
	13: "uint32",
	15: "sfixed32",
	16: "sfixed64",
	17: "sint32",
	18: "sint64",
}

// strictExtractionValidation controls whether a validation failure aborts extraction.
var strictExtractionValidation = true

// extractionDiagnostics aggregates field-parse and type-resolve diagnostics.
type extractionDiagnostics struct {
	totalFieldObjects   int
	parsedFieldObjects  int
	skippedFieldObjects int
	skippedFieldSamples []string
	unresolvedTypeRefs  map[string]int
	emptyMessages       []string
	placeholderHits     []string
	declaredTypes       int
	extractedTypes      int
	missingDeclarations []string
}

// newExtractionDiagnostics creates a diagnostic container for one extraction job.
func newExtractionDiagnostics() *extractionDiagnostics {
	return &extractionDiagnostics{
		unresolvedTypeRefs: make(map[string]int),
	}
}

// addSkippedField records an unparsed field sample and reason.
func (d *extractionDiagnostics) addSkippedField(fieldObject string, reason error) {
	if d == nil {
		return
	}
	d.totalFieldObjects++
	d.skippedFieldObjects++
	if len(d.skippedFieldSamples) < 20 {
		trimmed := strings.TrimSpace(fieldObject)
		if len(trimmed) > 140 {
			trimmed = trimmed[:140] + "..."
		}
		if reason != nil {
			d.skippedFieldSamples = append(d.skippedFieldSamples, fmt.Sprintf("%s | %s", reason.Error(), trimmed))
		} else {
			d.skippedFieldSamples = append(d.skippedFieldSamples, trimmed)
		}
	}
}

// addParsedField increments the count of successfully parsed fields.
func (d *extractionDiagnostics) addParsedField() {
	if d == nil {
		return
	}
	d.totalFieldObjects++
	d.parsedFieldObjects++
}

// addUnresolvedType increments unresolved type counts by reference name.
func (d *extractionDiagnostics) addUnresolvedType(ref string) {
	if d == nil {
		return
	}
	key := strings.TrimSpace(ref)
	if key == "" {
		key = "<empty>"
	}
	d.unresolvedTypeRefs[key]++
}

// SetStrictMode sets whether a validation failure aborts extraction.
func SetStrictMode(enabled bool) {
	strictExtractionValidation = enabled
}

// activeDiagnostics points at the diagnostic state of the current extraction job.
var activeDiagnostics *extractionDiagnostics

// Field-parse regexes cover the declaration forms found in minified bundles.
var (
	noRe                    = regexp.MustCompile(`(?:^|[,{]\s*)no:\s*(\d+)`)
	nameRe                  = regexp.MustCompile(`(?:^|[,{]\s*)name:\s*["']([^"']+)["']`)
	kindRe                  = regexp.MustCompile(`(?:^|[,{]\s*)kind:\s*["']([^"']+)["']`)
	enumTypeRe              = regexp.MustCompile(`[,\s]T:\s*[\w$.]+\.getEnumType\s*\(\s*([\w$.]+)\s*\)`)
	tRe                     = regexp.MustCompile(`[,\s]T:\s*([\w$.]+)`)
	oneofRe                 = regexp.MustCompile(`oneof:\s*["']([^"']+)["']`)
	repeatedRe              = regexp.MustCompile(`repeated:\s*(!0|true)`)
	optRe                   = regexp.MustCompile(`opt:\s*(!0|true)`)
	keyRe                   = regexp.MustCompile(`[,\s]K:\s*(\d+)`)
	mapValueRe              = regexp.MustCompile(`V:\s*\{([^}]*)\}`)
	mapValueKRe             = regexp.MustCompile(`(?:^|[,{]\s*)kind:\s*["'](\w+)["']`)
	mapValueTRe             = regexp.MustCompile(`[,\s]T:\s*([\w$.]+)`)
	shorthandTRe            = regexp.MustCompile(`(?:^|[,\{])\s*T\s*(?:[,\}])`)
	oneofNameRe             = regexp.MustCompile(`^[A-Za-z_][A-Za-z0-9_]*$`)
	fieldNameRe             = regexp.MustCompile(`^[A-Za-z_][A-Za-z0-9_]*$`)
	placeholderRe           = regexp.MustCompile(`^\s*(optional\s+|repeated\s+)?[A-Za-z_][A-Za-z0-9_.<>]*\s+(field_\d+|unknown(?:_[A-Za-z0-9_]+)?)\s*=\s*\d+\s*;`)
	varAliasRe              = regexp.MustCompile(`\b(?:let|const|var)\s+([\w$]+)\s*=\s*([\w$]+)\s*(?:[,;])`)
	assignmentAliasRe       = regexp.MustCompile(`(?:^|[;,({])\s*([\w$]+)\s*=\s*([\w$]+)\s*([,;}])`)
	webpackExportBlockRe    = regexp.MustCompile(`[\w$]+\.d\(\s*[\w$]+\s*,\s*\{`)
	webpackExportEntryRe    = regexp.MustCompile(`(?:^|[,\{])\s*([\w$]+)\s*:\s*\(\s*\)\s*=>\s*([\w$]+)`)
	moduleImportRe          = regexp.MustCompile(`(?:\b(?:var|let|const)\s+|,)\s*([\w$]+)\s*=\s*[\w$]+\(\s*(\d+)\s*\)`)
	typeNameDeclarationRe   = regexp.MustCompile(`(?:\bthis|[\w$]+)\.typeName\s*=\s*["']([\w.]+)["']`)
	serviceDeclarationRe    = regexp.MustCompile(`\{\s*typeName\s*:\s*["']([\w.]+)["']\s*,\s*methods\s*:`)
	messageDeclarationRe    = regexp.MustCompile(`\.makeMessageType\s*\(\s*["']([\w.]+)["']`)
	enumDeclarationRe       = regexp.MustCompile(`\.makeEnum\s*\(\s*["']([\w.]+)["']`)
	legacyEnumDeclarationRe = regexp.MustCompile(`\.setEnumType\s*\(\s*[\w$]+\s*,\s*["']([\w.]+)["']`)
	streamCloseRe           = regexp.MustCompile(`(?s)message\s+ExecClientControlMessage\s*\{.*?ExecClientStreamClose\s+stream_close\s*=\s*1\s*;`)
	shellStdoutRe           = regexp.MustCompile(`(?s)message\s+ShellStream\s*\{.*?ShellStreamStdout\s+stdout\s*=\s*1\s*;`)
)

// Field describes a protobuf field waiting to be rendered.
type Field struct {
	// No is the field number.
	No int `json:"no"`
	// Name is the field name.
	Name string `json:"name"`
	// Kind is scalar, message, enum, or map.
	Kind string `json:"kind"`
	// T holds a scalar number or a message-ref variable.
	T any `json:"T"`
	// Oneof is the mutually exclusive group this field belongs to.
	Oneof string `json:"oneof"`
	// Repeated means the field can repeat.
	Repeated bool `json:"repeated"`
	// Opt means the field is explicitly optional.
	Opt bool `json:"opt"`
	// MapKey is the scalar number of the map key.
	MapKey int `json:"K"`
	// MapValueKind is the scalar or message kind of the map value.
	MapValueKind string
	// MapValueT holds the scalar number or message ref of the map value.
	MapValueT any
}

// Message describes an extracted message and its source location.
type Message struct {
	// TypeName is the fully qualified message type name.
	TypeName string
	// VarName is the outer JS variable name.
	VarName string
	// InternalName is the inner JS class name.
	InternalName string
	// Fields is the message field list.
	Fields []Field
	// Package is the protocol package the message belongs to.
	Package string
	// ShortName is the nested type name inside the package.
	ShortName string
	// Pos is the message byte offset in the bundle.
	Pos int
	// ModuleStart is the start of the module that contains the message.
	ModuleStart int
}

// Enum describes an extracted enum and its source location.
type Enum struct {
	// TypeName is the fully qualified enum type name.
	TypeName string
	// VarName is the JS variable name for the enum.
	VarName string
	// Values is the enum value list.
	Values []EnumValue
	// Package is the protocol package the enum belongs to.
	Package string
	// ShortName is the nested type name inside the package.
	ShortName string
	// Pos is the enum byte offset in the bundle.
	Pos int
	// ModuleStart is the start of the module that contains the enum.
	ModuleStart int
}

// EnumValue describes a single enum number and name.
type EnumValue struct {
	// No is the enum number.
	No int
	// Name is the enum name.
	Name string
}

// Service describes an extracted service and its source location.
type Service struct {
	// TypeName is the fully qualified service type name.
	TypeName string
	// VarName is the JS variable name for the service.
	VarName string
	// Methods is the service method list.
	Methods []Method
	// Package is the protocol package the service belongs to.
	Package string
	// ShortName is the service name inside the package.
	ShortName string
	// Pos is the service byte offset in the bundle.
	Pos int
	// ModuleStart is the start of the module that contains the service.
	ModuleStart int
}

// Method describes an RPC method's input, output, and streaming mode.
type Method struct {
	// Name is the RPC method name.
	Name string
	// InputType is the input message ref variable.
	InputType string
	// OutputType is the output message ref variable.
	OutputType string
	// Kind is unary or a directional streaming call type.
	Kind string
}

// symbolDef stores the type, kind, and module location for a symbol.
type symbolDef struct {
	// TypeName is the fully qualified type name for the symbol.
	TypeName string
	// Pos is the symbol definition position.
	Pos int
	// Kind is message or enum.
	Kind string
	// ModuleStart is the start of the module that contains the symbol.
	ModuleStart int
}

// TypeResolver resolves protocol types from local symbols, aliases, and short names.
type TypeResolver struct {
	bySymbol      map[string][]symbolDef
	byAlias       map[string][]symbolDef
	byShort       map[string][]symbolDef
	moduleImports map[int]map[string]int
}

// aliasIndex stores alias sets by module and target symbol.
type aliasIndex map[int]map[string][]string
