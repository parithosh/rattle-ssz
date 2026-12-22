// Compares the library's verdict and root with dynamic-ssz's on the cases that examples/export.rs prints. The Go types
// are built by reflection, so any schema without a union has one.
package main

import (
	"bufio"
	"bytes"
	"encoding/hex"
	"encoding/json"
	"fmt"
	"math/big"
	"os"
	"reflect"
	"strconv"
	"strings"

	dynssz "github.com/pk910/dynamic-ssz"
)

type dims struct{ kind, size, max, bits []string }

func number(raw json.RawMessage) string {
	var s string
	if err := json.Unmarshal(raw, &s); err != nil {
		panic(err)
	}
	return s
}

// build gives the Go type for a description, adding a tag for each dimension down to the next struct.
func build(raw json.RawMessage, d *dims) reflect.Type {
	var node []json.RawMessage
	if err := json.Unmarshal(raw, &node); err != nil {
		panic(err)
	}
	kind := number(node[0])
	add := func(size, max, bits string) {
		d.kind = append(d.kind, kind)
		d.size = append(d.size, size)
		d.max = append(d.max, max)
		d.bits = append(d.bits, bits)
	}
	switch kind {
	case "bool", "uint8", "uint16", "uint32", "uint64", "int8", "int16", "int32", "int64", "float32", "float64":
		add("?", "?", "?")
		return map[string]reflect.Type{
			"bool": reflect.TypeFor[bool](), "uint8": reflect.TypeFor[uint8](), "uint16": reflect.TypeFor[uint16](),
			"uint32": reflect.TypeFor[uint32](), "uint64": reflect.TypeFor[uint64](), "int8": reflect.TypeFor[int8](),
			"int16": reflect.TypeFor[int16](), "int32": reflect.TypeFor[int32](), "int64": reflect.TypeFor[int64](),
			"float32": reflect.TypeFor[float32](), "float64": reflect.TypeFor[float64](),
		}[kind]
	case "uint128":
		add("?", "?", "?")
		return reflect.TypeFor[[16]byte]()
	case "uint256":
		add("?", "?", "?")
		return reflect.TypeFor[[32]byte]()
	case "bigint":
		add("?", number(node[1]), "?")
		return reflect.TypeFor[big.Int]()
	case "bitvector":
		add("?", "?", number(node[1]))
		return reflect.TypeFor[[]byte]()
	case "bitlist":
		add("?", number(node[1]), "?")
		return reflect.TypeFor[[]byte]()
	case "progressive-bitlist":
		add("?", "?", "?")
		return reflect.TypeFor[[]byte]()
	case "optional":
		add("?", "?", "?")
		return reflect.PointerTo(build(node[2], d))
	case "vector":
		add(number(node[1]), "?", "?")
		return reflect.SliceOf(build(node[2], d))
	case "list":
		add("?", number(node[1]), "?")
		return reflect.SliceOf(build(node[2], d))
	case "progressive-list":
		add("?", "?", "?")
		return reflect.SliceOf(build(node[2], d))
	case "container":
		mask := number(node[1])
		if mask != "" {
			kind = "progressive-container"
		}
		add("?", "?", "?")
		return record(node[2:], mask)
	}
	panic("unknown kind " + kind)
}

func record(fields []json.RawMessage, mask string) reflect.Type {
	var slots []int
	for i, c := range mask {
		if c == '1' {
			slots = append(slots, i)
		}
	}
	var out []reflect.StructField
	for i, f := range fields {
		var d dims
		t := build(f, &d)
		tag := fmt.Sprintf(`ssz-type:"%s"`, strings.Join(d.kind, ","))
		for name, xs := range map[string][]string{"ssz-size": d.size, "ssz-max": d.max, "ssz-bitsize": d.bits} {
			for len(xs) > 0 && xs[len(xs)-1] == "?" {
				xs = xs[:len(xs)-1]
			}
			if len(xs) > 0 {
				tag += fmt.Sprintf(` %s:"%s"`, name, strings.Join(xs, ","))
			}
		}
		if mask != "" {
			tag += fmt.Sprintf(` ssz-index:"%d"`, slots[i])
		}
		out = append(out, reflect.StructField{Name: "F" + strconv.Itoa(i), Type: t, Tag: reflect.StructTag(tag)})
	}
	return reflect.StructOf(out)
}

func theirs(t reflect.Type, wire []byte) (root string, why string) {
	defer func() {
		if r := recover(); r != nil {
			why = fmt.Sprintf("PANIC %v", r)
		}
	}()
	ds := dynssz.NewDynSsz(nil, dynssz.WithExtendedTypes())
	x := reflect.New(t)
	if err := ds.UnmarshalSSZ(x.Interface(), wire); err != nil {
		return "", err.Error()
	}
	again, err := ds.MarshalSSZ(x.Interface())
	if err != nil {
		return "", "marshal: " + err.Error()
	}
	if !bytes.Equal(again, wire) {
		return "", "marshals to " + hex.EncodeToString(again)
	}
	r, err := ds.HashTreeRoot(x.Interface())
	if err != nil {
		return "", "root: " + err.Error()
	}
	return hex.EncodeToString(r[:]), ""
}

func main() {
	in := bufio.NewReaderSize(os.Stdin, 1<<20)
	cases, accepted, differ := 0, 0, 0
	for {
		line, err := in.ReadBytes('\n')
		if err != nil {
			break
		}
		var c struct {
			Type       json.RawMessage
			Wire, Root string
		}
		if err := json.Unmarshal(line, &c); err != nil {
			panic(err)
		}
		var node []json.RawMessage
		if err := json.Unmarshal(c.Type, &node); err != nil {
			panic(err)
		}
		wire, _ := hex.DecodeString(c.Wire)
		root, why := theirs(record(node[2:], number(node[1])), wire)
		cases++
		if root != "" {
			accepted++
		}
		if root != c.Root {
			differ++
			if differ <= 40 {
				fmt.Printf("DIFFER type=%s wire=%s\n  ours=%q theirs=%q %s\n", c.Type, c.Wire, c.Root, root, why)
			}
		}
	}
	fmt.Printf("%d cases, %d accepted by dynamic-ssz, %d differ\n", cases, accepted, differ)
	if differ > 0 {
		os.Exit(1)
	}
}
