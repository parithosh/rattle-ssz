// Reads the cases that the Rust harness (main.rs) wrote, with our verdict, value, root and view of each, and compares
// four ways through dynamic-ssz: reflection, generated code, and the generated code's stream reader with a known and an
// unknown size. Prints one JSON line for each kind of disagreement on each schema, then the counts.
package main

import (
	"bufio"
	"bytes"
	"encoding/binary"
	"encoding/hex"
	"encoding/json"
	"fmt"
	"hash/fnv"
	"io"
	"math"
	"math/big"
	"os"
	"reflect"
	"strconv"
	"strings"
	"time"

	dynssz "github.com/pk910/dynamic-ssz"
	"parity/types"
)

type schema struct {
	ID        int                 `json:"id"`
	Features  []string            `json:"features"`
	Mutations []string            `json:"mutations"`
	Presets   []map[string]uint64 `json:"presets"`
	Type      any                 `json:"type"`
	View      any                 `json:"view"`
}

func must(err error) {
	if err != nil {
		panic(err)
	}
}

func deref(v reflect.Value) reflect.Value {
	for v.Kind() == reflect.Pointer || v.Kind() == reflect.Interface {
		if v.IsNil() {
			return reflect.Value{}
		}
		v = v.Elem()
	}
	return v
}

// dump writes a value in the form that main.rs's dump has: the schema says how to read it.
func dump(node any, v reflect.Value, out *bytes.Buffer) {
	n := node.([]any)
	kind := n[0].(string)
	if kind == "optional" || kind == "optlist" {
		// A union holds its option's pointer in an interface.
		if v.Kind() == reflect.Interface {
			v = v.Elem()
		}
		if v.IsNil() {
			out.WriteString(map[string]string{"optional": "~", "optlist": "[]"}[kind])
			return
		}
		out.WriteString(map[string]string{"optional": "!", "optlist": "["}[kind])
		dump(n[1], v.Elem(), out)
		if kind == "optlist" {
			out.WriteByte(']')
		}
		return
	}
	v = deref(v)
	if !v.IsValid() {
		out.WriteString("NIL")
		return
	}
	items := func(t any) {
		out.WriteByte('[')
		for i := 0; i < v.Len(); i++ {
			dump(t, v.Index(i), out)
		}
		out.WriteByte(']')
	}
	raw := func() []byte {
		if v.Kind() == reflect.Array {
			b := make([]byte, v.Len())
			reflect.Copy(reflect.ValueOf(b), v)
			return b
		}
		return v.Bytes()
	}
	switch kind {
	case "bool":
		out.WriteString(map[bool]string{false: "f", true: "t"}[v.Bool()])
	case "uint8", "uint16", "uint32", "uint64":
		fmt.Fprintf(out, "u%d;", v.Uint())
	case "time":
		fmt.Fprintf(out, "u%d;", uint64(v.Interface().(time.Time).Unix()))
	case "int8", "int16", "int32", "int64":
		fmt.Fprintf(out, "i%d;", v.Int())
	case "float32":
		fmt.Fprintf(out, "F%d;", math.Float32bits(float32(v.Interface().(float32))))
	case "float64":
		fmt.Fprintf(out, "F%d;", math.Float64bits(v.Float()))
	case "bigint":
		x := v.Interface().(big.Int)
		fmt.Fprintf(out, "%s%x;", map[bool]string{false: "+", true: "-"}[x.Sign() < 0], x.Bytes())
	case "uint128", "uint256":
		fmt.Fprintf(out, "x%x;", raw())
	case "string":
		fmt.Fprintf(out, "b%x;", v.String())
	case "bytes", "bytelist":
		fmt.Fprintf(out, "b%x;", raw())
	case "bitvector", "bitlist", "pbitlist":
		// Padding and the delimiter are part of the wire, which is compared itself: the bytes stand for the bits.
		fmt.Fprintf(out, "B%x;", raw())
	case "vector", "list":
		items(n[2])
	case "plist":
		items(n[1])
	case "container", "pcontainer":
		out.WriteByte('{')
		for _, f := range n[2].([]any) {
			f := f.([]any)
			dump(f[len(f)-1], v.FieldByName(f[0].(string)), out)
		}
		out.WriteByte('}')
	case "wrapper":
		dump(n[1], v.FieldByName("Data"), out)
	case "union", "cunion":
		sel := uint8(v.FieldByName("Variant").Uint())
		for _, o := range n[2].([]any) {
			o := o.([]any)
			if uint8(o[0].(float64)) == sel {
				fmt.Fprintf(out, "<%d:", sel)
				if o[1].([]any)[0] == "none" {
					out.WriteByte('n')
				} else {
					dump(o[1], v.FieldByName("Data"), out)
				}
				out.WriteByte('>')
			}
		}
	default:
		panic("unknown kind " + kind)
	}
}

type outcome struct {
	stage string // where it stopped: "" for all the way, else decode, size, marshal, root, tree, panic
	err   string
	bytes []byte
	root  [32]byte
	dump  uint64
	text  string
}

type engine struct {
	name string
	run  func(ds *dynssz.DynSsz, x any, wire []byte) error
	opts []dynssz.DynSszOption
}

// chunky hands out a few bytes a read, so that the stream decoder has to refill.
type chunky struct {
	r io.Reader
	n int
}

func (c *chunky) Read(p []byte) (int, error) {
	c.n = c.n%7 + 1
	if len(p) > c.n {
		p = p[:c.n]
	}
	return c.r.Read(p)
}

var slow = []dynssz.DynSszOption{dynssz.WithExtendedTypes(), dynssz.WithNoDelegation(), dynssz.WithNoFastSsz()}
var fast = []dynssz.DynSszOption{dynssz.WithExtendedTypes(), dynssz.WithStreamReaderBufferSize(64), dynssz.WithStreamWriterBufferSize(64)}
var engines = []engine{
	{"reflection", func(ds *dynssz.DynSsz, x any, w []byte) error { return ds.UnmarshalSSZ(x, w) }, slow},
	{"generated", func(ds *dynssz.DynSsz, x any, w []byte) error { return ds.UnmarshalSSZ(x, w) }, fast},
	{"stream", func(ds *dynssz.DynSsz, x any, w []byte) error {
		return ds.UnmarshalSSZReader(x, &chunky{bytes.NewReader(w), len(w)}, len(w))
	}, fast},
	{"stream-open", func(ds *dynssz.DynSsz, x any, w []byte) error {
		return ds.UnmarshalSSZReader(x, &chunky{bytes.NewReader(w), len(w)}, -1)
	}, fast},
}

func run(e engine, ds *dynssz.DynSsz, s *schema, wire []byte, full bool) (r outcome, x any) {
	defer func() {
		if p := recover(); p != nil {
			r.stage, r.err = "panic", fmt.Sprint(p)
		}
	}()
	x = types.New[s.ID]()
	if err := e.run(ds, x, wire); err != nil {
		r.stage, r.err = "decode", err.Error()
		return
	}
	var b bytes.Buffer
	dump(s.Type, reflect.ValueOf(x), &b)
	h := fnv.New64a()
	h.Write(b.Bytes())
	r.dump, r.text = h.Sum64(), b.String()
	if n, err := ds.SizeSSZ(x); err != nil || n != len(wire) {
		r.stage, r.err = "size", fmt.Sprint(n, err)
		return
	}
	var err error
	if e.name == "stream" {
		var w bytes.Buffer
		err = ds.MarshalSSZWriter(x, &w)
		r.bytes = w.Bytes()
	} else {
		r.bytes, err = ds.MarshalSSZ(x)
	}
	if err != nil {
		r.stage, r.err = "marshal", err.Error()
		return
	}
	if r.root, err = ds.HashTreeRoot(x); err != nil {
		r.stage, r.err = "root", err.Error()
		return
	}
	if full && e.name != "stream-open" {
		t, err := ds.GetTree(x)
		if err != nil {
			r.stage, r.err = "tree", err.Error()
		} else if !bytes.Equal(t.Hash(), r.root[:]) {
			r.stage, r.err = "tree", "GetTree's root differs from HashTreeRoot's"
		}
	}
	return
}

func main() {
	var all []*schema
	f, err := os.Open(os.Args[1])
	must(err)
	sc := bufio.NewScanner(f)
	sc.Buffer(nil, 1<<26)
	for sc.Scan() {
		s := new(schema)
		must(json.Unmarshal(sc.Bytes(), s))
		all = append(all, s)
	}
	in := bufio.NewReaderSize(os.Stdin, 1<<20)
	read := func(n int) []byte {
		b := make([]byte, n)
		_, err := io.ReadFull(in, b)
		must(err)
		return b
	}
	u32 := func() int { return int(binary.LittleEndian.Uint32(read(4))) }
	counts := map[string]int{}
	seen := map[string]int{}
	smallest := map[string]string{}
	report := func(s *schema, preset int, kind, engine, what, detail string, wire []byte) {
		counts["differ "+engine+" "+what]++
		key := strconv.Itoa(s.ID) + engine + what
		seen[key]++
		if old, ok := smallest[key]; ok && len(wire) >= len(old) {
			return
		}
		smallest[key] = string(wire)
		if seen[key] > 5 {
			return
		}
		line, _ := json.Marshal(map[string]any{"schema": s.ID, "preset": preset, "case": kind, "engine": engine, "what": what,
			"detail": detail, "wire": hex.EncodeToString(wire), "features": s.Features, "mutations": s.Mutations})
		fmt.Println(string(line))
	}
	instances := map[string]*dynssz.DynSsz{}
	broken := map[string]bool{}
	for {
		if _, err := in.Peek(1); err == io.EOF {
			break
		}
		s := all[u32()]
		head := read(2)
		preset, damaged := int(head[0]), head[1] == 1
		wire := read(u32())
		ok := read(1)[0] == 1
		root := [32]byte(read(32))
		want := binary.LittleEndian.Uint64(read(8))
		view := read(1)[0]
		viewWire := read(u32())
		viewRoot := [32]byte(read(32))
		kind := map[bool]string{false: "valid", true: "damaged"}[damaged]
		counts["cases "+kind]++
		counts[fmt.Sprintf("ours accepts=%v %s", ok, kind)]++
		for _, e := range engines {
			key := e.name[:3] + strconv.Itoa(s.ID) + "/" + strconv.Itoa(preset)
			ds := instances[key]
			if ds == nil {
				specs := map[string]any{}
				for k, v := range s.Presets[preset] {
					specs[k] = v
				}
				ds = dynssz.NewDynSsz(specs, e.opts...)
				instances[key] = ds
				if err := ds.ValidateType(reflect.TypeOf(types.New[s.ID]())); err != nil {
					report(s, preset, kind, e.name, "type", err.Error(), nil)
					broken[key] = true
				}
			}
			if broken[key] {
				counts["skipped, type refused"]++
				continue
			}
			r, x := run(e, ds, s, wire, counts["cases valid"]%7 == 0)
			counts["runs"]++
			switch {
			case ok && r.stage != "":
				report(s, preset, kind, e.name, r.stage+" refused, ours accepts", r.err, wire)
			case !ok && r.stage != "decode":
				report(s, preset, kind, e.name, "accepted, ours refuses", r.stage+" "+r.err+" "+r.text, wire)
			case ok && r.dump != want:
				report(s, preset, kind, e.name, "value", r.text, wire)
			case ok && !bytes.Equal(r.bytes, wire):
				report(s, preset, kind, e.name, "bytes", hex.EncodeToString(r.bytes), wire)
			case ok && r.root != root:
				report(s, preset, kind, e.name, "root", hex.EncodeToString(r.root[:])+" ours "+hex.EncodeToString(root[:]), wire)
			default:
				counts["agree"]++
				if view != 0 && !strings.HasPrefix(e.name, "stream") {
					counts["views"]++
					func() {
						defer func() {
							if p := recover(); p != nil {
								report(s, preset, kind, e.name, "view panic", fmt.Sprint(p), wire)
							}
						}()
						opt := dynssz.WithViewDescriptor(types.View[s.ID])
						b, err := ds.MarshalSSZ(x, opt)
						if err != nil {
							report(s, preset, kind, e.name, "view marshal", err.Error(), wire)
							return
						}
						if view == 2 || !bytes.Equal(b, viewWire) {
							report(s, preset, kind, e.name, "view bytes", hex.EncodeToString(b)+" ours "+hex.EncodeToString(viewWire), wire)
							return
						}
						h, err := ds.HashTreeRoot(x, opt)
						if err != nil || h != viewRoot {
							report(s, preset, kind, e.name, "view root", fmt.Sprint(err)+hex.EncodeToString(h[:]), wire)
							return
						}
						y := types.New[s.ID]()
						if err := ds.UnmarshalSSZ(y, b, opt); err != nil {
							report(s, preset, kind, e.name, "view decode", err.Error(), b)
							return
						}
						if c, err := ds.MarshalSSZ(y, opt); err != nil || !bytes.Equal(b, c) {
							report(s, preset, kind, e.name, "view round trip", fmt.Sprint(err), b)
						}
					}()
				}
			}
		}
	}
	b, _ := json.Marshal(counts)
	fmt.Println(string(b))
}
