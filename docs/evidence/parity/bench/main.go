// Times dynamic-ssz with the arguments, checks and doubling loop of bench/src/main.rs: DIR CASE ROOT [OP].
// MODE=reflection turns its generated code off. build.sh puts this file beside the types and builds it at v1.4.0 and at main.
package main

import (
	"bytes"
	"encoding/hex"
	"encoding/json"
	"fmt"
	"io"
	"os"
	"reflect"
	"strconv"
	"strings"
	"time"

	"gopkg.in/yaml.v2"

	ssz "github.com/pk910/dynamic-ssz"
	"github.com/pk910/dynamic-ssz/spectests/codegen"
	deneb "github.com/pk910/dynamic-ssz/spectests/parity-deneb"
	"github.com/pk910/dynamic-ssz/treeproof"
)

func check(err error) {
	if err != nil {
		panic(err)
	}
}

func assert(ok bool, what string) {
	if !ok {
		panic(what)
	}
}

func options() []ssz.DynSszOption {
	if os.Getenv("MODE") == "reflection" {
		return []ssz.DynSszOption{ssz.WithNoDelegation(), ssz.WithNoFastSsz()}
	}
	return nil
}

func minimal() map[string]any {
	text, err := os.ReadFile(os.Getenv("PRESET"))
	check(err)
	specs := map[string]any{}
	check(yaml.Unmarshal(text, &specs))
	return specs
}

func measure(op string, run func()) {
	for n := 1; ; n *= 2 {
		start := time.Now()
		for i := 0; i < n; i++ {
			run()
		}
		if d := time.Since(start); d >= time.Second {
			fmt.Printf("%s %d %d ns/op\n", op, n, d.Nanoseconds()/int64(n))
			return
		}
	}
}

// counter takes the encoding as a socket would, and keeps nothing.
type counter struct{ n int }

func (c *counter) Write(p []byte) (int, error) { c.n += len(p); return len(p), nil }

// source hides that the bytes are in memory.
type source struct{ r io.Reader }

func (s source) Read(p []byte) (int, error) { return s.r.Read(p) }

func root(ds *ssz.DynSsz, v any) [32]byte {
	if b, ok := v.(*deneb.SignedBeaconBlock); ok {
		v = b.Message
	}
	r, err := ds.HashTreeRoot(v)
	check(err)
	return r
}

func bench(ds *ssz.DynSsz, make func() any, input []byte, want [32]byte, op string) {
	decode := func() any {
		v := make()
		check(ds.UnmarshalSSZ(v, input))
		return v
	}
	verify := func(v any) {
		b, err := ds.MarshalSSZ(v)
		check(err)
		assert(bytes.Equal(b, input), "bytes differ")
		assert(root(ds, v) == want, "root differs")
	}
	value := decode()
	verify(value)
	fmt.Printf("validated %d bytes\n", len(input))
	switch op {
	case "":
	case "Unmarshal":
		var last any
		measure(op, func() { last = decode() })
		verify(last)
	case "Marshal":
		var last []byte
		measure(op, func() { b, err := ds.MarshalSSZ(value); check(err); last = b })
		assert(bytes.Equal(last, input), "bytes differ after timing")
	case "HashTreeRoot":
		var last [32]byte
		measure(op, func() { last = root(ds, value) })
		assert(last == want, "root differs after timing")
	case "UnmarshalReader":
		var last any
		measure(op, func() {
			last = make()
			check(ds.UnmarshalSSZReader(last, source{bytes.NewReader(input)}, len(input)))
		})
		verify(last)
	case "MarshalWriter":
		var all bytes.Buffer
		check(ds.MarshalSSZWriter(value, &all))
		assert(bytes.Equal(all.Bytes(), input), "stream differs")
		sent := 0
		measure(op, func() { var c counter; check(ds.MarshalSSZWriter(value, &c)); sent = c.n })
		assert(sent == len(input), "sent another length")
	case "Tree", "Prove", "ProveMany", "Verify", "VerifyMany":
		var indices []int
		for _, s := range strings.Split(os.Getenv("INDICES"), ",") {
			i, err := strconv.Atoi(s)
			check(err)
			indices = append(indices, i)
		}
		v := value
		if b, ok := v.(*deneb.SignedBeaconBlock); ok {
			v = b.Message
		}
		tree, err := ds.GetTree(v)
		check(err)
		one, err := tree.Prove(indices[0])
		check(err)
		many, err := tree.ProveMulti(indices)
		check(err)
		single := func(p *treeproof.Proof) bool { ok, err := treeproof.VerifyProof(want[:], p); check(err); return ok }
		multi := func(p *treeproof.Multiproof) bool {
			ok, err := treeproof.VerifyMultiproof(want[:], p.Hashes, p.Leaves, p.Indices)
			check(err)
			return ok
		}
		assert(single(one) && multi(many), "proof")
		fmt.Printf("proof %d siblings, multiproof %d helpers\n", len(one.Hashes), len(many.Hashes))
		ok := true
		switch op {
		case "Tree":
			measure(op, func() { tree, err = ds.GetTree(v); check(err) })
			ok = bytes.Equal(tree.Hash(), want[:])
		case "Prove":
			measure(op, func() { one, err = tree.Prove(indices[0]); check(err) })
			ok = single(one)
		case "ProveMany":
			measure(op, func() { many, err = tree.ProveMulti(indices); check(err) })
			ok = multi(many)
		case "Verify":
			measure(op, func() { ok = single(one) && ok })
		case "VerifyMany":
			measure(op, func() { ok = multi(many) && ok })
		}
		assert(ok, "proof after timing")
	default:
		panic("unknown operation")
	}
}

// twoPresets does the mainnet and the minimal fixture in turn, in one process: one iteration does both.
func twoPresets(dir string, name string, make func() any, op string) {
	var data [2][]byte
	var want [2][32]byte
	var v [2]any
	ds := [2]*ssz.DynSsz{ssz.NewDynSsz(nil, options()...), ssz.NewDynSsz(minimal(), options()...)}
	for i, p := range []string{"mainnet", "minimal"} {
		var err error
		data[i], err = os.ReadFile(dir + "/" + name + "-" + p + ".ssz")
		check(err)
		meta, err := os.ReadFile(dir + "/" + name + "-" + p + "-meta.json")
		check(err)
		var m struct{ Htr string }
		check(json.Unmarshal(meta, &m))
		h, err := hex.DecodeString(m.Htr)
		check(err)
		want[i] = [32]byte(h)
		v[i] = make()
		check(ds[i].UnmarshalSSZ(v[i], data[i]))
		assert(root(ds[i], v[i]) == want[i], "root differs")
	}
	fmt.Printf("validated %d bytes\n", len(data[0])+len(data[1]))
	switch op {
	case "Unmarshal":
		measure(op, func() {
			for i := range ds {
				v[i] = make()
				check(ds[i].UnmarshalSSZ(v[i], data[i]))
			}
		})
		assert(root(ds[0], v[0]) == want[0] && root(ds[1], v[1]) == want[1], "root after timing")
	case "Marshal":
		var out [2][]byte
		measure(op, func() {
			for i := range ds {
				b, err := ds[i].MarshalSSZ(v[i])
				check(err)
				out[i] = b
			}
		})
		assert(bytes.Equal(out[0], data[0]) && bytes.Equal(out[1], data[1]), "bytes after timing")
	case "HashTreeRoot":
		var r [2][32]byte
		measure(op, func() { r[0], r[1] = root(ds[0], v[0]), root(ds[1], v[1]) })
		assert(r == want, "root after timing")
	case "PresetSchema":
		// A new instance for a preset, up to the type's checked descriptor.
		specs := minimal()
		t := reflect.TypeOf(make())
		measure(op, func() { check(ssz.NewDynSsz(specs, options()...).ValidateType(t)) })
	default:
		panic("unknown operation")
	}
}

func main() {
	dir, name, op := os.Args[1], os.Args[2], ""
	if len(os.Args) > 4 {
		op = os.Args[4]
	}
	block, state := func() any { return new(deneb.SignedBeaconBlock) }, func() any { return new(deneb.BeaconState) }
	switch name {
	case "two-blocks":
		twoPresets(dir, "block", block, op)
		return
	case "two-states":
		twoPresets(dir, "state", state, op)
		return
	}
	h, err := hex.DecodeString(os.Args[3])
	check(err)
	input, err := os.ReadFile(dir + "/" + name + ".ssz")
	check(err)
	ds := ssz.NewDynSsz(nil, options()...)
	if strings.HasSuffix(name, "-minimal") {
		ds = ssz.NewDynSsz(minimal(), options()...)
	}
	of := map[bool]func() any{true: block, false: state}[strings.HasPrefix(name, "block")]
	if strings.HasPrefix(name, "gloas-block") {
		of = func() any { return new(codegen.GloasBeaconBlock) }
	} else if strings.HasPrefix(name, "gloas-state") {
		of = func() any { return new(codegen.GloasBeaconState) }
	}
	bench(ds, of, input, [32]byte(h), op)
}
