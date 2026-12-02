#!/usr/bin/env bash

# Calcuate the sum of distances between each adjacent pair
sed 's/^/r/' part1.input | # We need to prepend an `r` so that start position is explicit
	tr 'roygbv' '012345' |    # Numbers are easier for the math that follows
	fold -w1 |                # Splits one char per line
	{
		mapfile -t n # Convert lines to array
		dist=0
		for ((i = 0; i < ${#n[@]} - 1; i++)); do # Loop over everything but the last element
			if ((n[i] == n[i + 1])); then           # If we have r->r or o->o etc. the distance is 6
				dist=$((dist + 6))
			elif ((n[i] > n[i + 1])); then          # We need to wrap around in the pattern
				dist=$((dist + (n[i + 1] + 6 - n[i]))) # Add 6 to the lesser index to fix the math
			else
				dist=$((dist + (n[i + 1] - n[i]))) # Simple case, step forward without wrapping
			fi
		done

		echo "${dist}"
	}

# Part 2 follows the same algorithm we implemented in Rust
cat part1.input |
	tr 'roygbv' '012345' |
	fold -w1 |
	{
		mapfile -t n
		declare -A counts
		for node in "${n[@]}"; do # Create a frequency map
			((++counts["${node}"]))
		done

		dist=0
		cur=0

		while ((${#counts[@]} > 0)); do # While counts has >= 1 element
			for idx in {6..1}; do          # We want the further thing away, therefore start at 6
				desired=$(((cur + idx) % 6))  # If the map contains the element we want

				count="${counts[${desired}]}" # See if we have any of this element to pull
				if ((count > 0)); then        # If we do...
					# The distance is now 1 step at the length between cur->desired and (count-1) of desired->desired (6)
					dist=$((dist + ((idx) + 6 * (count - 1))))

					unset 'counts["${desired}"]' # Remove the entry from the map
					cur="${desired}"             # Update our current position
					break
				fi
			done
		done

		echo "${dist}"
	}
