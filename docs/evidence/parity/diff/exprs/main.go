// Compares our reading of each expression that exprs.rs prints with dynamic-ssz's ResolveSpecValue.
package main

import (
	"bufio"
	"fmt"
	"os"
	"strings"

	dynssz "github.com/pk910/dynamic-ssz"
)

func main() {
	specs := map[string]any{"A": uint64(1), "B": uint64(3), "C": uint64(12), "Z": uint64(0), "M": ^uint64(0), "P_32": uint64(32), "_q": uint64(1) << 40}
	counts, shown := map[string]int{}, 0
	in := bufio.NewScanner(os.Stdin)
	for i := 0; in.Scan(); i++ {
		if i%100000 == 0 {
			ds = dynssz.NewDynSsz(specs) // the instance caches every expression
		}
		p := strings.Split(in.Text(), "\x01")
		theirs := "bad"
		if ok, n, err := ds.ResolveSpecValue(p[0]); err == nil && ok {
			theirs = fmt.Sprint(n)
		} else if err == nil {
			theirs = "unknown"
		}
		counts["expressions"]++
		switch theirs {
		case "bad", "unknown":
			counts["theirs "+theirs]++
		default:
			counts["theirs value"]++
		}
		if theirs != p[1] {
			counts["differ ours "+map[bool]string{true: "bad", false: "other"}[p[1] == "bad"]]++
			if !strings.Contains(p[2], "large") {
				counts["differ without large numbers"]++
			}
			if shown++; shown < 10 {
				fmt.Printf("%q ours %s theirs %s features %s\n", p[0], p[1], theirs, p[2])
			}
		}
	}
	fmt.Println(counts)
}

var ds *dynssz.DynSsz
