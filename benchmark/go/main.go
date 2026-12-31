package main

import (
	"fmt"
	"os"
	"slices"
)

func lcg(x uint64) uint64 { return (x*1103515245 + 12345) % 2147483648 }

func mandel(n uint64) uint64 {
	var inside uint64
	size := float64(n)
	for py := range n {
		ci := 2.0*float64(py)/size - 1.0
		for px := range n {
			cr := 3.0*float64(px)/size - 2.0
			zr, zi := 0.0, 0.0
			i := 0
			for i < 100 && zr*zr+zi*zi <= 4.0 {
				zr, zi = zr*zr-zi*zi+cr, 2.0*zr*zi+ci
				i++
			}
			if i == 100 {
				inside++
			}
		}
	}
	return inside
}

func sieve(n uint64) uint64 {
	composite := make([]bool, n+1)
	var count uint64
	for i := uint64(2); i <= n; i++ {
		if !composite[i] {
			count++
			for j := i * i; j <= n; j += i {
				composite[j] = true
			}
		}
	}
	return count
}

func hashmap(n uint64) uint64 {
	counts := map[uint64]uint64{}
	x := uint64(42)
	for range n {
		x = lcg(x)
		counts[x%1000003]++
	}
	var most uint64
	for _, c := range counts {
		most = max(most, c)
	}
	return uint64(len(counts))*1000 + most
}

func sortTask(n uint64) uint64 {
	v := []uint64{}
	x := uint64(42)
	for range n {
		x = lcg(x)
		v = append(v, x)
	}
	slices.Sort(v)
	var acc uint64
	for i := uint64(0); i < n; i += 1000 {
		acc = (acc*31 + v[i]) % 1000000007
	}
	return acc
}

func main() {
	if len(os.Args) < 2 {
		return
	}
	switch os.Args[1] {
	case "mandel":
		fmt.Println(mandel(1000))
	case "sieve":
		fmt.Println(sieve(20000000))
	case "map":
		fmt.Println(hashmap(5000000))
	case "sort":
		fmt.Println(sortTask(3000000))
	}
}
