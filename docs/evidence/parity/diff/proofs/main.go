// Compares the proofs that proofs.rs printed with those of dynamic-ssz's trees, and the verdicts on damaged ones.
package main

import (
	"bufio"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"fmt"
	"os"
	"reflect"

	dynssz "github.com/pk910/dynamic-ssz"
	"github.com/pk910/dynamic-ssz/hasher"
	"github.com/pk910/dynamic-ssz/treeproof"
	"parity/types"
)

// loose names what a request has that our strict functions refuse, and `prove_overlapping` and dynamic-ssz answer: the
// root itself, one index twice, or an index and one above it.
func loose(indices []int) string {
	seen := map[int]bool{}
	for _, i := range indices {
		if i == 1 {
			return " (index 1)"
		}
		if seen[i] {
			return " (an index twice)"
		}
		seen[i] = true
	}
	for i := range seen {
		for j := i / 2; j > 0; j /= 2 {
			if seen[j] {
				return " (an index and one above it)"
			}
		}
	}
	return ""
}

type parts [2][]string
type line struct {
	Schema         int
	Wire, Root     string
	Swapped        string
	Wide           []string
	SwappedOne     []string `json:"swapped_one"`
	Indices        []int
	Shapes, Harms  []int
	One, Many      *parts
	Damaged        *struct {
		Index   int
		One     parts
		OneOk   bool `json:"one_ok"`
		Indices []int
		Many    parts
		ManyOk  bool `json:"many_ok"`
	}
}

func unhex(xs []string) [][]byte {
	out := make([][]byte, len(xs))
	for i, x := range xs {
		out[i], _ = hex.DecodeString(x)
	}
	return out
}
func texts(xs [][]byte) []string {
	out := make([]string, len(xs))
	for i, x := range xs {
		out[i] = hex.EncodeToString(x)
	}
	return out
}
func must(err error) {
	if err != nil {
		panic(err)
	}
}

// SHA-256 of the two halves swapped, as proofs.rs has it.
var swapped, _ = hasher.AlgorithmFor(func(dst, in []byte) error {
	for i := 0; i+64 <= len(in); i += 64 {
		var pair [64]byte
		copy(pair[:32], in[i+32:i+64])
		copy(pair[32:], in[i:i+32])
		h := sha256.Sum256(pair[:])
		copy(dst[i/2:], h[:])
	}
	return nil
}, 32)

// Hashes over chunks of 32, 40, 48 and 64 bytes, as proofs.rs has them.
var wide = func() (out []*hasher.Algorithm) {
	for _, n := range []int{32, 40, 48, 64} {
		alg, err := hasher.AlgorithmFor(func(dst, in []byte) error {
			for i := 0; i+2*n <= len(in); i += 2 * n {
				l, r := in[i:i+n], in[i+n:i+2*n]
				a := sha256.Sum256(append(append([]byte{}, l[:32]...), r[:32]...))
				b := sha256.Sum256(append(append([]byte{}, l[n-32:]...), r[n-32:]...))
				copy(dst[i/2:i/2+n], append(a[:], b[:]...))
			}
			return nil
		}, n)
		must(err)
		out = append(out, alg)
	}
	return
}()

func main() {
	var presets []map[string]any
	f, err := os.Open(os.Args[1])
	must(err)
	sc := bufio.NewScanner(f)
	sc.Buffer(nil, 1<<26)
	for sc.Scan() {
		var s struct{ Presets []map[string]uint64 }
		must(json.Unmarshal(sc.Bytes(), &s))
		m := map[string]any{}
		for k, v := range s.Presets[0] {
			m[k] = v
		}
		presets = append(presets, m)
	}
	ds := map[int]*dynssz.DynSsz{}
	counts, best := map[string]int{}, map[string]string{}
	in := bufio.NewScanner(os.Stdin)
	in.Buffer(nil, 1<<26)
	for in.Scan() {
		var l line
		must(json.Unmarshal(in.Bytes(), &l))
		d := ds[l.Schema]
		if d == nil {
			d = dynssz.NewDynSsz(presets[l.Schema], dynssz.WithExtendedTypes())
			ds[l.Schema] = d
		}
		differ := func(what, detail string) {
			counts["differ "+what]++
			text := fmt.Sprintf("%s: schema %d wire %s root %s indices %v damaged %+v shapes %v harms %v: %s", what, l.Schema, l.Wire, l.Root, l.Indices, l.Damaged, l.Shapes, l.Harms, detail)
			if old, ok := best[what]; !ok || len(text) < len(old) {
				best[what] = text
			}
		}
		try := func(what string, f func() error) (err error) {
			defer func() {
				if p := recover(); p != nil {
					differ(what+" panic", fmt.Sprint(p))
				}
			}()
			return f()
		}
		x := types.New[l.Schema]()
		w, _ := hex.DecodeString(l.Wire)
		must(d.UnmarshalSSZ(x, w))
		tree, err := d.GetTree(x)
		must(err)
		counts["values"]++
		if hex.EncodeToString(tree.Hash()) != l.Root {
			differ("root", "")
			continue
		}
		root := tree.Hash()
		counts["roots under another hash"]++
		if r, err := d.HashTreeRoot(x, dynssz.WithHashAlgorithm(swapped)); err != nil || hex.EncodeToString(r[:]) != l.Swapped {
			differ("root under another hash", fmt.Sprintf("ours %s theirs %x %v", l.Swapped, r, err))
		}
		for i, alg := range wide {
			counts["roots over other chunks"]++
			if r, err := d.HashTreeRootTo(x, nil, dynssz.WithHashAlgorithm(alg)); err != nil || hex.EncodeToString(r) != l.Wide[i] {
				differ(fmt.Sprintf("root over chunks of %d", alg.ChunkSize()), fmt.Sprintf("ours %s theirs %x %v", l.Wide[i], r, err))
			}
		}
		if t, err := d.GetTree(x, dynssz.WithHashAlgorithm(swapped)); err != nil {
			differ("tree under another hash", err.Error())
		} else if p, err := t.Prove(l.Indices[0]); err == nil && l.SwappedOne != nil && !reflect.DeepEqual(texts(p.Hashes), append([]string{}, l.SwappedOne...)) {
			differ("proof under another hash", "")
		}
		var one *treeproof.Proof
		err = try("prove", func() (err error) { one, err = tree.Prove(l.Indices[0]); return })
		counts["single proofs"]++
		if (err == nil) != (l.One != nil) {
			differ("single verdict"+loose(l.Indices[:1]), fmt.Sprintf("ours %v theirs %v", l.One != nil, err))
		} else if err == nil && (hex.EncodeToString(one.Leaf) != l.One[0][0] || !reflect.DeepEqual(texts(one.Hashes), append([]string{}, l.One[1]...))) {
			differ("single proof", fmt.Sprint(texts(one.Hashes), l.One))
		}
		var many *treeproof.Multiproof
		err = try("prove many", func() (err error) { many, err = tree.ProveMulti(l.Indices); return })
		counts["multiproofs"]++
		if kind := loose(l.Indices); kind != "" {
			counts["multiproofs of overlapping indices"+kind]++
		}
		if (err == nil) != (l.Many != nil) {
			differ("multi verdict"+loose(l.Indices), fmt.Sprintf("ours %v theirs %v", l.Many != nil, err))
			if err == nil {
				ok, err := treeproof.VerifyMultiproof(root, many.Hashes, many.Leaves, many.Indices)
				counts[fmt.Sprintf("theirs proved what ours refused, and verifies it: %v", ok && err == nil)]++
			}
		} else if err == nil && (!reflect.DeepEqual(texts(many.Leaves), l.Many[0]) || !reflect.DeepEqual(texts(many.Hashes), append([]string{}, l.Many[1]...))) {
			differ("multiproof", fmt.Sprint(texts(many.Leaves), texts(many.Hashes), *l.Many))
		}
		if l.Damaged != nil {
			g := l.Damaged
			var ok bool
			err = try("verify", func() (err error) {
				ok, err = treeproof.VerifyProof(root, &treeproof.Proof{Index: g.Index, Leaf: unhex(g.One[0])[0], Hashes: unhex(g.One[1])})
				return
			})
			counts["single verdicts"]++
			counts[fmt.Sprintf("single accepted by ours: %v", g.OneOk)]++
			if (ok && err == nil) != g.OneOk {
				differ("verify"+loose([]int{g.Index}), fmt.Sprintf("ours %v theirs %v %v", g.OneOk, ok, err))
			}
			ok = false
			err = try("verify many", func() (err error) {
				ok, err = treeproof.VerifyMultiproof(root, unhex(g.Many[1]), unhex(g.Many[0]), g.Indices)
				return
			})
			counts["multi verdicts"+loose(g.Indices)]++
			counts[fmt.Sprintf("multi accepted by ours: %v", g.ManyOk)]++
			if (ok && err == nil) != g.ManyOk {
				differ("verify many"+loose(g.Indices), fmt.Sprintf("ours %v theirs %v %v", g.ManyOk, ok, err))
			}
		}
	}
	for _, b := range best {
		fmt.Println(b)
	}
	b, _ := json.Marshal(counts)
	fmt.Println(string(b))
}
