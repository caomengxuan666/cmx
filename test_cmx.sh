#!/bin/bash
# CMX comprehensive test script (final fixed version)

GREEN='\033[0;32m'
RED='\033[0;31m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m'

TOTAL_TESTS=0
PASSED_TESTS=0
FAILED_TESTS=0
SKIPPED_TESTS=0

declare -a FAILED_TESTS_NAMES
declare -a FAILED_TESTS_DETAILS

print_header() {
    echo -e "\n${BLUE}========================================${NC}"
    echo -e "${BLUE}$1${NC}"
    echo -e "${BLUE}========================================${NC}\n"
}

print_test() {
    echo -e "\n${YELLOW}[TEST]${NC} $1"
}

print_pass() {
    echo -e "${GREEN}[PASS]${NC} $1"
    ((PASSED++)) || true
}

print_fail() {
    echo -e "${RED}[FAIL]${NC} $1"
    ((FAILED_TESTS++)) || true
    FAILED_TESTS_NAMES+=("$1")
    FAILED_TESTS_DETAILS+=("$2")
}

print_skip() {
    echo -e "${YELLOW}[SKIP]${NC} $1"
    ((SKIPPED_TESTS++)) || true
}

safe_run() {
    local timeout=$1
    shift
    local cmd="$@"
    
    timeout $timeout bash -c "$cmd" 2>&1 | tail -20 || echo "TIMEOUT"
}

check_prerequisites() {
    print_header "Checking prerequisites"
    
    if [ ! -f "./run.sh" ]; then
        print_fail "run.sh script does not exist"
        return 1
    fi
    print_pass "run.sh script exists"
    
    if [ ! -d "target/release" ]; then
        print_fail "Build artifacts do not exist"
        return 1
    fi
    print_pass "Build artifacts exist"
    
    return 0
}

test_help() {
    print_test "Help information"
    if ./run.sh --help > /dev/null 2>&1; then
        print_pass "Help information OK"
    else
        print_fail "Help information abnormal" ""
    fi
    ((TOTAL_TESTS++)) || true
}

test_version() {
    print_test "Version information"
    local output
    output=$(./run.sh --version 2>&1)
    if [ -n "$output" ]; then
        print_pass "Version information OK"
    else
        print_fail "Version information abnormal" "$output"
    fi
    ((TOTAL_TESTS++)) || true
}

test_model_list() {
    print_test "Model management"
    local output
    output=$(./run.sh model list 2>&1 | head -5)
    if echo "$output" | grep -q "qwen\|model"; then
        print_pass "Model list OK"
    else
        print_fail "Model list abnormal" "$output"
    fi
    ((TOTAL_TESTS++)) || true
}

test_prompt_show() {
    print_test "Prompt display"
    local output
    output=$(./run.sh prompt show 2>&1 | head -5)
    if echo "$output" | grep -q "prompt"; then
        print_pass "Prompt display OK"
    else
        print_fail "Prompt display abnormal" "$output"
    fi
    ((TOTAL_TESTS++)) || true
}

test_session_list() {
    print_test "Session list"
    local output
    output=$(./run.sh list-sessions 2>&1 | head -5)
    if echo "$output" | grep -q "session\|no"; then
        print_pass "Session list OK"
    else
        print_fail "Session list abnormal" "$output"
    fi
    ((TOTAL_TESTS++)) || true
}

test_config_file() {
    print_test "Config file"
    if [ -f ~/.cmx/config.toml ] || [ -f ~/.cmx/prompt.txt ]; then
        print_pass "Config file exists"
    else
        print_skip "Config file does not exist"
    fi
    ((TOTAL_TESTS++)) || true
}

test_script_permissions() {
    print_test "Script permissions"
    if [ -x "./run.sh" ]; then
        print_pass "run.sh is executable"
    else
        print_fail "run.sh is not executable" ""
    fi
    ((TOTAL_TESTS++)) || true
}

test_build_artifacts() {
    print_test "Build artifacts"
    local has_binary=false
    [ -f "target/release/cmx" ] && has_binary=true
    local has_lib=false
    find target/release/build -name "libllama.so" | grep -q . && has_lib=true
    
    if [ "$has_binary" = "true" ] && [ "$has_lib" = "true" ]; then
        print_pass "Build artifacts complete"
    else
        print_fail "Build artifacts incomplete" "binary:$has_binary lib:$has_lib"
    fi
    ((TOTAL_TESTS++)) || true
}

test_file_structure() {
    print_test "File structure"
    local missing=0
    [ ! -f "Cargo.toml" ] && ((missing++))
    [ ! -f "README_ZH.md" ] && ((missing++))
    [ ! -f "run.sh" ] && ((missing++))
    [ ! -f "install.sh" ] && ((missing++))
    
    if [ $missing -eq 0 ]; then
        print_pass "File structure complete"
    else
        print_fail "Missing $missing files" ""
    fi
    ((TOTAL_TESTS++)) || true
}

test_documentation() {
    print_test "Documentation files"
    local exists=0
    [ -f "README_ZH.md" ] && ((exists++))
    [ -f "SETUP.md" ] && ((exists++))
    [ -f "INSTALL_SUMMARY.md" ] && ((exists++))
    
    if [ $exists -ge 2 ]; then
        print_pass "Documentation complete ($exists/3)"
    else
        print_fail "Documentation incomplete ($exists/3)"
    fi
    ((TOTAL_TESTS++)) || true
}

test_empty_query() {
    print_test "Empty query handling"
    local output
    output=$(timeout 3 ./run.sh 2>&1 | head -5 || true)
    if echo "$output" | grep -q "GPU\|model\|llama\|cmx"; then
        print_pass "Start interactive mode on empty query"
    else
        print_fail "Empty query handling abnormal" "$output"
    fi
    ((TOTAL_TESTS++)) || true
}

test_single_query() {
    print_test "Single query"
    local output
    output=$(safe_run 15 "./run.sh 'list current directory'")
    if echo "$output" | grep -q "\"command\""; then
        print_pass "Single query successful"
    else
        print_fail "Single query failed or timeout" "Output: $output"
    fi
    ((TOTAL_TESTS++)) || true
}

test_complex_query() {
    print_test "Complex query"
    local output
    output=$(safe_run 15 "./run.sh 'find files larger than 10MB'")
    if echo "$output" | grep -q "\"command\""; then
        print_pass "Complex query successful"
    else
        print_fail "Complex query failed or timeout" "Output: $output"
    fi
    ((TOTAL_TESTS++)) || true
}

test_explain_mode() {
    print_test "Explain mode"
    local output
    output=$(safe_run 15 "./run.sh --explain 'check disk space'")
    if echo "$output" | grep -q "📝"; then
        print_pass "Explain mode successful"
    else
        print_fail "Explain mode failed or timeout" "Output: $output"
    fi
    ((TOTAL_TESTS++)) || true
}

test_teach_mode() {
    print_test "Teach mode"
    local output
    output=$(safe_run 15 "./run.sh --teach 'find files'")
    if echo "$output" | grep -q "📚"; then
        print_pass "Teach mode successful"
    else
        print_fail "Teach mode failed or timeout" "Output: $output"
    fi
    ((TOTAL_TESTS++)) || true
}

test_output_format() {
    print_test "Output format"
    local output
    output=$(safe_run 15 "./run.sh 'list files'")
    if echo "$output" | grep -q "\"command\""; then
        print_pass "Output format correct"
    else
        print_fail "Output format incorrect" "Output: $output"
    fi
    ((TOTAL_TESTS++)) || true
}

main() {
    print_header "CMX Comprehensive Test Suite"
    
    if ! check_prerequisites; then
        echo -e "\n${RED}Prerequisites check failed${NC}"
        exit 1
    fi
    
    echo -e "${BLUE}Note: Model inference tests have 15s timeout${NC}\n"
    
    # Quick test
    test_help
    test_version
    test_model_list
    test_prompt_show
    test_session_list
    test_config_file
    test_script_permissions
    test_build_artifacts
    test_file_structure
    test_documentation
    test_empty_query
    
    # Model inference test
    test_single_query
    test_complex_query
    test_explain_mode
    test_teach_mode
    test_output_format
    
    # Result
    print_header "Test Results"
    
    local pass_rate=0
    [ $TOTAL_TESTS -gt 0 ] && pass_rate=$(( PASSED_TESTS * 100 / TOTAL_TESTS ))
    
    echo -e "Total tests: ${BLUE}$TOTAL_TESTS${NC}"
    echo -e "Passed: ${GREEN}$PASSED_TESTS${NC}"
    echo -e "Failed: ${RED}$FAILED_TESTS${NC}"
    echo -e "Skipped: ${YELLOW}$SKIPPED_TESTS${NC}"
    echo -e "Pass rate: ${BLUE}${pass_rate}%${NC}"
    
    if [ $FAILED_TESTS -gt 0 ]; then
        echo -e "\n${RED}Failed tests:${NC}"
        for i in "${!FAILED_TESTS_NAMES[@]}"; do
            echo -e "\n${RED}✗${NC} ${FAILED_TESTS_NAMES[$i]}"
            echo "   ${FAILED_TESTS_DETAILS[$i]}"
        done
    fi
    
    echo -e "\n${BLUE}========================================${NC}"
    if [ $FAILED_TESTS -eq 0 ]; then
        echo -e "${GREEN}✓ All tests passed!${NC}"
        echo -e "${BLUE}========================================${NC}\n"
        exit 0
    else
        echo -e "${RED}✗ $FAILED_TESTS tests failed${NC}"
        echo -e "${BLUE}========================================${NC}\n"
        exit 1
    fi
}

main
