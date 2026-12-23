package types

import dynssz "github.com/pk910/dynamic-ssz"

type Tree struct {
	Value    uint64
	Children []*Tree `ssz-max:"4"`
}

type Chain struct {
	Tag  uint8
	Next *Chain `ssz-type:"optional-list"`
}

type ChoiceOptions struct {
	None dynssz.None
	Leaf uint32
	Kids []*Choice `ssz-max:"3"`
}

type Choice struct {
	U dynssz.Union[ChoiceOptions]
}

type Growing struct {
	A uint16     `ssz-index:"0"`
	K []*Growing `ssz-type:"progressive-list" ssz-index:"2"`
	B []byte     `ssz-index:"3" ssz-max:"6"`
}

type Pairs struct {
	P [2][]*Pairs `ssz-max:"?,2"`
	X []byte      `ssz-max:"5"`
}

var New = []func() any{
	func() any { return new(Tree) }, func() any { return new(Chain) }, func() any { return new(Choice) },
	func() any { return new(Growing) }, func() any { return new(Pairs) },
}
