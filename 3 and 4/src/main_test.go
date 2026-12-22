package main

import "testing"

func TestCalcMovements1(t *testing.T) {
	forward := "oygbv"
	result := calculateMovementCount(forward)
	if result != 5 {
		t.Errorf("Expected 5, got %d", result)
	}
}

func TestCalcMovements2(t *testing.T) {
	forward := "vv"
	result := calculateMovementCount(forward)
	if result != 11 {
		t.Errorf("Expected 11, got %d", result)
	}
}

func TestCalcMovements3(t *testing.T) {
	forward := "bo"
	result := calculateMovementCount(forward)
	if result != 7 {
		t.Errorf("Expected 7, got %d", result)
	}
}

func TestMaxMoves(t *testing.T) {
	forward := "rybryb"
	result := calculateMaxMoves(forward)
	if result != 32 {
		t.Errorf("Expected 32, got %d", result)
	}
}
