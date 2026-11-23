package aoc2023;

import static org.junit.jupiter.api.Assertions.assertEquals;

import java.util.List;

import org.junit.jupiter.api.Test;

import java.io.IOException;

class Day08Test {
  @Test
  void testAdjListParser() throws IOException {
    String input = TestLoader.loadInput("/day08/test1.txt").split("\n\n")[1];
    var result = Day08.parseAdjList(input);
    assertEquals(List.of("BBB", "BBB"), result.get("AAA"));
    assertEquals(List.of("AAA", "ZZZ"), result.get("BBB"));
    assertEquals(List.of("ZZZ", "ZZZ"), result.get("ZZZ"));
  }

  @Test
  void testPart1t1() throws IOException {
    String input = TestLoader.loadInput("/day08/test1.txt");
    assertEquals(6, Day08.part1(input));
  }

  @Test
  void runPart1() throws IOException {
    String input = TestLoader.loadInput("/day08/real.txt");
    System.out.println(Day08.part1(input));
  }
}
