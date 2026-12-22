// Times dynamic-ssz v1.4.0 (generated code) on Gloas inputs, with the same arguments, checks and doubling
// loop as bench/src/main.rs: DIR CASE ROOT [HashTreeRoot|Marshal|Unmarshal].
// Build: copy to tests/spectests/bench/ of pk910/dynamic-ssz at v1.4.0, run tests/spectests/codegen/generate.sh, go build ./bench.
package main

import (
	"bytes"
	"encoding/hex"
	"fmt"
	"os"
	"strings"
	"time"

	ssz "github.com/pk910/dynamic-ssz"
	"github.com/pk910/dynamic-ssz/spectests/codegen"
)

var ds = ssz.NewDynSsz(nil)

func check(err error) {
	if err != nil {
		panic(err)
	}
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

func bench[T any](input []byte, want [32]byte, op string) {
	decode := func() *T {
		v := new(T)
		check(ds.UnmarshalSSZ(v, input))
		return v
	}
	verify := func(v *T) {
		b, err := ds.MarshalSSZ(v)
		check(err)
		if !bytes.Equal(b, input) {
			panic("bytes differ")
		}
		r, err := ds.HashTreeRoot(v)
		check(err)
		if r != want {
			panic(fmt.Sprintf("root %x, want %x", r, want))
		}
	}
	value := decode()
	verify(value)
	fmt.Printf("validated %d bytes\n", len(input))
	switch op {
	case "":
	case "Unmarshal":
		var last *T
		measure(op, func() { last = decode() })
		verify(last)
	case "Marshal":
		var last []byte
		measure(op, func() {
			var err error
			last, err = ds.MarshalSSZ(value)
			check(err)
		})
		if !bytes.Equal(last, input) {
			panic("bytes differ after timing")
		}
	case "HashTreeRoot":
		var last [32]byte
		measure(op, func() {
			var err error
			last, err = ds.HashTreeRoot(value)
			check(err)
		})
		if last != want {
			panic("root differs after timing")
		}
	default:
		panic("unknown operation")
	}
}

func main() {
	dir, name, op := os.Args[1], os.Args[2], ""
	if len(os.Args) > 4 {
		op = os.Args[4]
	}
	h, err := hex.DecodeString(os.Args[3])
	check(err)
	want := [32]byte(h)
	input, err := os.ReadFile(dir + "/" + name + ".ssz")
	check(err)
	switch {
	case strings.HasPrefix(name, "gloas-block-"):
		bench[codegen.GloasBeaconBlock](input, want, op)
	case strings.HasPrefix(name, "gloas-state-"):
		bench[codegen.GloasBeaconState](input, want, op)
	default:
		panic("unknown case")
	}
}
