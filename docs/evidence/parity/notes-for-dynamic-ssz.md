# Notes for the author of dynamic-ssz

We compared rattle-ssz with dynamic-ssz `1f48646` and v1.5.0 on millions of random values and damaged encodings, through reflection, generated code and both stream readers. On every schema that both libraries can state, they gave the same verdict, value, bytes and root. We found no crash and no difference between your two engines. Thank you for a library that made such a good opponent.

Two things came up beside that. You know at least one of them already, and neither has been filed as an issue. A third, that a tag could not give a list a capacity of 0, is solved in v1.5.0: we checked that `ssz-max:"empty"` refuses `04000000 0100000000000000` and takes `04000000`.

## Options of a compatible union are not checked against each other

```go
type T struct {
	U dynssz.CompatibleUnion[struct {
		A uint8
		B uint16
	}]
}
// v1.5.0 still accepts 04000000 01 01, variant 1 with Data uint8(1). EIP-8016 makes the type itself illegal.
```

`tests/sszspecs/divergences_test.go` already lists this as a known divergence, and the documentation leaves the check to the author of the schema. The rule needs the types only, so it could run once, when the type is analyzed.

## Multiproofs of nested or repeated indices

`ProveMulti` and `VerifyMultiproof` take the index 1, one index twice, and an index together with one above it. The pseudocode in consensus-specs' merkle-proofs.md takes them too, so this is no bug. Your verifier is in fact stricter than that text: for a node and its ancestor, it checks the ancestor's value against its children, where the pseudocode does not compare them. In a tree of four leaves we changed one leaf at a time under fourteen such requests, and your verifier refused each one. EthLib's multiproofs and our `prove_many` refuse the request itself, and EIP-8364's compact multiproofs forbid nested indices. We added `prove_overlapping` and `verify_overlapping`, which take what yours take, and gave the same proofs and verdicts on 46,100 random requests, 26,089 of them overlapping. A sentence in the documentation would help people who move proofs between libraries.
