package com.example.shop.money;

// source: invented
public class StoreRating {

    private double totalScore;
    private int votes;

    public void vote(int stars) {
        totalScore += stars;
        votes++;
    }

    public double average() {
        return votes == 0 ? 0 : totalScore / votes;
    }
}
