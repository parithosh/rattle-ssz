package main

import (
	"fmt"

	dynssz "github.com/pk910/dynamic-ssz"
	"github.com/pk910/dynamic-ssz/treeproof"
)

type S struct{ A, B, C, D uint64 }

func try(name string, tree *treeproof.Node, idx []int, change func(l, h [][]byte) ([][]byte, [][]byte)) {
	defer func() {
		if p := recover(); p != nil {
			fmt.Println(name, "PANIC", p)
		}
	}()
	m, err := tree.ProveMulti(idx)
	if err != nil {
		fmt.Println(name, "prove:", err)
		return
	}
	l, h := m.Leaves, m.Hashes
	if change != nil {
		l, h = change(l, h)
	}
	ok, err := treeproof.VerifyMultiproof(tree.Hash(), h, l, idx)
	fmt.Println(name, idx, "leaves", len(l), "helpers", len(h), "verifies:", ok, err)
}

func main() {
	ds := dynssz.NewDynSsz(nil)
	tree, _ := ds.GetTree(&S{1, 2, 3, 4})
	bad := make([]byte, 32)
	bad[0] = 99
	for _, idx := range [][]int{{4, 4}, {4, 5, 4}, {4, 2}, {2, 4}, {2, 4, 5}, {4, 5, 6, 7, 4}, {4, 5, 2}, {1}, {1, 4}, {4, 1}, {4, 6, 4}, {4, 6, 2}, {5, 5}, {5,2}} {
		try("honest       ", tree, idx, nil)
		for k := range idx {
			try(fmt.Sprint("leaf ", k, " wrong "), tree, idx, func(l, h [][]byte) ([][]byte, [][]byte) {
				c := append([][]byte{}, l...)
				c[k] = bad
				return c, h
			})
		}
	}
	for _, i := range []int{0, 1, -1, 4} {
		p, err := tree.Prove(i)
		fmt.Println("prove", i, p != nil, err)
		if p != nil {
			fmt.Println(treeproof.VerifyProof(tree.Hash(), p))
		}
	}
}
