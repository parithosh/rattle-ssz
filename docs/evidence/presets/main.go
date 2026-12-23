// Reads the cases that tools/check-presets.sh writes, and runs each through dynamic-ssz with the same preset file: it must
// accept the same bytes, write them back and give the same root. main.go PRESET CASES. run.sh puts this file beside the
// types of dynamic-ssz's own spec tests. MODE=reflection turns its generated code off.
package main

import (
	"bufio"
	"bytes"
	"encoding/hex"
	"fmt"
	"os"
	"reflect"
	"strings"

	"gopkg.in/yaml.v2"

	ssz "github.com/pk910/dynamic-ssz"
	"github.com/pk910/dynamic-ssz/spectests/codegen"
)

func check(err error) {
	if err != nil {
		panic(err)
	}
}

// decode returns no error for bytes that it accepts. A panic is a failure of its own.
func decode(ds *ssz.DynSsz, t reflect.Type, input []byte) (v any, err error) {
	defer func() {
		if r := recover(); r != nil {
			err = fmt.Errorf("PANIC %v", r)
		}
	}()
	v = reflect.New(t).Interface()
	return v, ds.UnmarshalSSZ(v, input)
}

func main() {
	text, err := os.ReadFile(os.Args[1])
	check(err)
	specs := map[string]any{}
	check(yaml.Unmarshal(text, &specs))
	var options []ssz.DynSszOption
	if os.Getenv("MODE") == "reflection" {
		options = append(options, ssz.WithNoDelegation(), ssz.WithNoFastSsz())
	}
	ds := ssz.NewDynSsz(specs, options...)
	types := map[string]any{TYPES}
	file, err := os.Open(os.Args[2])
	check(err)
	lines := bufio.NewScanner(file)
	lines.Buffer(nil, 1<<26)
	accepted, refused, differ, unlimited, without := 0, 0, 0, 0, map[string]bool{}
	kinds := map[string]int{}
	for lines.Scan() {
		f := strings.Fields(lines.Text())
		if len(f) < 4 {
			f = append(f, "")
		}
		name := f[0] + " " + f[1]
		zero, ok := types[name]
		if !ok {
			without[name] = true
			continue
		}
		input, err := hex.DecodeString(f[3])
		check(err)
		v, err := decode(ds, reflect.TypeOf(zero), input)
		if f[2] == "limit" && err == nil {
			unlimited++
			continue
		}
		if (err == nil) != (len(f[2]) == 64) {
			differ++
			kinds[fmt.Sprintf("%s: ours %s, theirs %v", name, f[2], err)]++
			continue
		}
		if err != nil {
			refused++
			continue
		}
		accepted++
		out, err := ds.MarshalSSZ(v)
		check(err)
		root, err := ds.HashTreeRoot(v)
		check(err)
		if !bytes.Equal(out, input) || hex.EncodeToString(root[:]) != f[2] {
			differ++
			kinds[name+": bytes or root"]++
		}
	}
	check(lines.Err())
	fmt.Printf("%d types, %d cases accepted and %d refused by both, %d differ, %d past a limit that the Go type doesn't state; %d types not in the spec tests\n", len(types), accepted, refused, differ, unlimited, len(without))
	for k, n := range kinds {
		fmt.Println(n, k)
	}
}
