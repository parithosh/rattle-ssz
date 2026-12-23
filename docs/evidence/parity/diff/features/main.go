// dynamic-ssz's side of features.rs: the root of a list without a limit.
package main

import (
	"fmt"

	dynssz "github.com/pk910/dynamic-ssz"
)

type wrap struct {
	L []uint64
}
type hidden struct {
	A int16 `ssz-index:"0"`
}
type zero struct {
	L []uint64 `ssz-max:"0"`
}
type clash struct {
	U dynssz.CompatibleUnion[struct {
		A uint8
		B uint16
	}]
}
type flag struct {
	A struct{ B []bool `ssz-max:"3"` }
}

func main() {
	ds := dynssz.NewDynSsz(nil, dynssz.WithExtendedTypes())
	for _, n := range []int{0, 1, 3, 4, 5, 9, 33} {
		x := wrap{}
		for i := 1; i <= n; i++ {
			x.L = append(x.L, uint64(i))
		}
		r, err := ds.HashTreeRoot(&x)
		fmt.Printf("list of %d without a limit: %x %v\n", n, r, err)
	}
	b, err := ds.MarshalSSZ(&hidden{-2})
	fmt.Println("int16 in a progressive container:", b, err)
	b, err = ds.MarshalSSZ(&zero{L: []uint64{1}})
	fmt.Println("ssz-max 0 takes one item:", len(b), err)
	u := clash{}
	u.U.Variant, u.U.Data = 1, uint8(1)
	b, err = ds.MarshalSSZ(&u)
	fmt.Println("compatible union of uint8 and uint16:", b, err)
	fmt.Println("an error says where:", ds.UnmarshalSSZ(&flag{}, []byte{4, 0, 0, 0, 4, 0, 0, 0, 1, 2}))
}
