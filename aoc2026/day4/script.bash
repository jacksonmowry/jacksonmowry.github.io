#!/usr/bin/env bash

cat part1.input | {
    mapfile -t n
    for line in "${n[@]}"; do
        for ((length=0; length < ${#line[@]}; length++)); do

        done
    done
}
