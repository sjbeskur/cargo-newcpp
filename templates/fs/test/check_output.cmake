cmake_minimum_required(VERSION 3.16)

execute_process(
    COMMAND "${PROGRAM}"
    RESULT_VARIABLE result
    OUTPUT_VARIABLE output
    ERROR_VARIABLE error
    OUTPUT_STRIP_TRAILING_WHITESPACE
)
if(NOT result STREQUAL "0")
    message(FATAL_ERROR "The executable failed (${result}): ${error}")
endif()
if(NOT output STREQUAL "Hello, C++!")
    message(FATAL_ERROR "Expected 'Hello, C++!', got '${output}'")
endif()
