package main

import (
	"fmt"
	"os"
	"strings"
)

var acceptedChars = []rune{'r', 'o', 'y', 'g', 'b', 'v'}

func main() {
	instructions, err := readInstructions()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error reading instructions: %v\n", err)
		os.Exit(1)
	}

	calc := calculateMovementCount(instructions)
	fmt.Printf("Movements = %d\n", calc)

	maxMoves := calculateMaxMoves(instructions)
	fmt.Printf("Max = %d\n", maxMoves)
}

func calculateMaxMoves(input string) int32 {
	freqMap := make(map[rune]int32)
	for _, char := range input {
		freqMap[char]++
	}

	var total int32 = 0
	previousPosition := 'r'

	for _, l := range []rune{'r', 'v', 'b', 'g', 'y', 'o'} {
		if count, exists := freqMap[l]; exists && count > 0 {
			dist := calculateDistance(previousPosition, l)
			total += dist
			total += (count - 1) * 6
			previousPosition = l
		}
	}
	return total
}

func calculateMovementCount(input string) int32 {
	var movements int32 = 0
	var previous rune = 'r'

	for _, c := range input {
		if !contains(acceptedChars, c) {
			continue
		}
		movedNumber := calculateDistance(previous, c)
		movements += movedNumber
		previous = c
	}
	return movements
}

func calculateDistance(previous, current rune) int32 {
	prevIdx := indexOf(acceptedChars, previous)
	currIdx := indexOf(acceptedChars, current)

	if prevIdx < currIdx {
		return int32(currIdx - prevIdx)
	}

	return int32((6 - prevIdx) + currIdx)
}

func readInstructions() (string, error) {
	content, err := os.ReadFile("../data.txt")
	if err != nil {
		return "", err
	}
	return strings.TrimSpace(string(content)), nil
}

func contains(slice []rune, r rune) bool {
	for _, v := range slice {
		if v == r {
			return true
		}
	}
	return false
}

func indexOf(slice []rune, r rune) int {
	for i, v := range slice {
		if v == r {
			return i
		}
	}
	return -1
}
