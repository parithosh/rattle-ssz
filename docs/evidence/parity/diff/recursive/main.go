// Compares recursive.rs's cases with dynamic-ssz's reflection and generated code on the same types that contain themselves.
package main

import (
	"bufio"
	"bytes"
	"encoding/hex"
	"encoding/json"
	"fmt"
	"os"

	dynssz "github.com/pk910/dynamic-ssz"
	"parity/recursive/types"
)

type line struct {
	Type  int
	Kind  string
	Wire  string
	Ok    bool
	Root  string
	Depth int
}

func main() {
	generated := dynssz.NewDynSsz(nil, dynssz.WithExtendedTypes())
	reflection := dynssz.NewDynSsz(nil, dynssz.WithExtendedTypes(), dynssz.WithNoDelegation(), dynssz.WithNoFastSsz())
	counts, best := map[string]int{}, map[string]string{}
	in := bufio.NewScanner(os.Stdin)
	in.Buffer(nil, 1<<26)
	for in.Scan() {
		var l line
		if err := json.Unmarshal(in.Bytes(), &l); err != nil {
			panic(err)
		}
		wire, _ := hex.DecodeString(l.Wire)
		counts["cases "+l.Kind]++
		counts[fmt.Sprintf("ours accepts %v", l.Ok)]++
		counts[fmt.Sprintf("nested %d deep", l.Depth)]++
		for name, ds := range map[string]*dynssz.DynSsz{"generated": generated, "reflection": reflection} {
			for _, stream := range []bool{false, true} {
				counts["runs"]++
				what, detail := "", ""
				func() {
					defer func() {
						if p := recover(); p != nil {
							what, detail = "panic", fmt.Sprint(p)
						}
					}()
					x := types.New[l.Type]()
					var err error
					if stream {
						err = ds.UnmarshalSSZReader(x, bytes.NewReader(wire), -1)
					} else {
						err = ds.UnmarshalSSZ(x, wire)
					}
					if (err == nil) != l.Ok {
						what, detail = "verdict", fmt.Sprintf("ours %v theirs %v", l.Ok, err)
						return
					}
					if err != nil {
						return
					}
					b, err := ds.MarshalSSZ(x)
					if err != nil || !bytes.Equal(b, wire) {
						what, detail = "bytes", fmt.Sprintf("%x %v", b, err)
						return
					}
					r, err := ds.HashTreeRoot(x)
					if err != nil || hex.EncodeToString(r[:]) != l.Root {
						what, detail = "root", fmt.Sprintf("%x %v ours %s", r, err, l.Root)
					}
				}()
				if what == "" {
					counts["agree"]++
					continue
				}
				key := fmt.Sprintf("%s %v type %d %s", name, stream, l.Type, what)
				counts["differ "+key]++
				if old, ok := best[key]; !ok || len(l.Wire) < len(old) {
					best[key] = l.Wire + " " + detail
				}
			}
		}
	}
	for k, v := range best {
		fmt.Println(k, v)
	}
	b, _ := json.Marshal(counts)
	fmt.Println(string(b))
}
