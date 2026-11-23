package aoc2023;

import java.util.HashMap;
import java.util.List;

class Day08 {
  static HashMap<String, List<String>> parseAdjList(String input) {
    var lines = input.split("\n");
    HashMap<String, List<String>> result = new HashMap<>();
    for (var line: lines) {
      var key = line.substring(0, 3);
      var left = line.substring(7, 10);
      var right = line.substring(12, 15);
      result.put(key, List.of(left, right));
    }
    return result;
  }

  static int part1(String input) {
    var x = input.split("\n\n");
    var instructions = x[0];
    var network = x[1];
    var adjList = parseAdjList(network);
    
    var state = "AAA";
    var steps = 0;
    while (true) {
      for (int i = 0; i < instructions.length(); i++) {
        var dir = instructions.charAt(i);
        if (dir == 'L') {
          state = adjList.get(state).get(0);
        } else {
          state = adjList.get(state).get(1);
        }
        steps++;
        if (state.equals("ZZZ")) {
          return steps;
        }
      }
    }
  }
}
