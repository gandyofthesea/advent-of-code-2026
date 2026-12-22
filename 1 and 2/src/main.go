package main

import (
	"bufio"
	"fmt"
	"os"
	"sort"
	"strconv"
	"strings"
)

func main() {
	upper := getSortDirection()
	numbers, err := grabData()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error reading data: %v\n", err)
		os.Exit(1)
	}

	var res []int32
	if upper {
		res = byFrequency(numbers, upperSet)
	} else {
		res = byFrequency(numbers, lowerSet)
	}

	fmt.Println(res[0] * res[1] * res[2])
}

func upperSet(freqMap map[int32]int) []struct {
	key   int32
	count int
} {
	var pairs []struct {
		key   int32
		count int
	}
	for k, v := range freqMap {
		pairs = append(pairs, struct {
			key   int32
			count int
		}{k, v})
	}
	sort.Slice(pairs, func(i, j int) bool {
		return pairs[i].count > pairs[j].count
	})
	return pairs
}

func lowerSet(freqMap map[int32]int) []struct {
	key   int32
	count int
} {
	var pairs []struct {
		key   int32
		count int
	}
	for k, v := range freqMap {
		pairs = append(pairs, struct {
			key   int32
			count int
		}{k, v})
	}
	sort.Slice(pairs, func(i, j int) bool {
		return pairs[i].count < pairs[j].count
	})
	return pairs
}

func getSortDirection() bool {
	fmt.Println("Do you want the uppermost 3 (0) or lowermost 3 (1)?")
	reader := bufio.NewReader(os.Stdin)
	input, _ := reader.ReadString('\n')
	input = strings.TrimSpace(input)

	if input == "0" {
		return true
	}
	return false
}

func grabData() ([]int32, error) {
	content, err := os.ReadFile("../data.txt")
	if err != nil {
		return nil, err
	}

	var numbers []int32
	for _, line := range strings.Split(string(content), "\n") {
		line = strings.TrimSpace(line)
		if line == "" {
			continue
		}
		num, err := strconv.ParseInt(line, 10, 32)
		if err != nil {
			continue
		}
		numbers = append(numbers, int32(num))
	}
	return numbers, nil
}

func byFrequency(data []int32, sortFunc func(map[int32]int) []struct {
	key   int32
	count int
}) []int32 {
	freqMap := make(map[int32]int)
	for _, num := range data {
		freqMap[num]++
	}

	if len(freqMap) < 3 {
		fmt.Fprintln(os.Stderr, "dataset contains too few results")
		os.Exit(1)
	}

	sorted := sortFunc(freqMap)
	result := make([]int32, 3)
	for i := 0; i < 3; i++ {
		result[i] = sorted[i].key
	}
	return result
}
