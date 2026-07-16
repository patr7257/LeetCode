# CLAUDE.md

## What this is

A personal collection of Java solutions to LeetCode problems. The repo is an
IntelliJ IDEA project (see `LeetCode.iml`), not a Maven or Gradle build: there
is no `pom.xml` or `build.gradle`, so there is no dependency manager and no
test runner configured.

## Layout

- `src/algorithms/<n>. <Problem Name>/` holds one folder per LeetCode problem,
  numbered by LeetCode problem id (for example `1. Two Sum`,
  `2. Add Two Numbers`). Each folder contains:
  - `description`: the plain text problem statement copied from LeetCode
    (examples, constraints, follow up notes).
  - `solution.java`: a `Solution` class with the method signature LeetCode
    expects (for example `twoSum`, `addTwoNumbers`), to be filled in.
- `src/main/App.java`: a minimal `leetcode.example` package with a
  `Hello World` entry point. It is the only folder registered as a source
  root in `LeetCode.iml`, so `src/algorithms` is not wired into a compiled
  module; each `solution.java` is written and reasoned about as a
  standalone LeetCode submission, not built as part of this project.
- `.idea/`: IntelliJ project metadata (code style settings, module list).

## Conventions

- One folder per problem under `src/algorithms`, named `<id>. <Title>`
  matching the LeetCode title exactly.
- `solution.java` uses the class name `Solution` and the method signature
  LeetCode provides for that problem, with the body left to implement.
- Helper types referenced by a signature (for example `ListNode` in
  `2. Add Two Numbers`) are documented with the same comment block LeetCode
  shows on the problem page, directly above the `Solution` class.

## How to run or test a solution

There is no build tool or test suite in this repo. To work on a problem:

1. Open the folder for that problem under `src/algorithms`.
2. Implement the method body in `solution.java`.
3. Paste the class into the LeetCode online editor for that problem (or a
   local scratch file with a `main` method) to compile and run it, since
   `solution.java` files are not part of a compilable module here.

## Adding a new problem

Create a new folder `src/algorithms/<id>. <Title>` with a `description` file
(the LeetCode problem text) and a `solution.java` file (the `Solution` class
with the expected method signature, body left empty for later
implementation).
