add_test(
    NAME ${PROJECT_NAME}.smoke
    COMMAND "${CMAKE_COMMAND}"
        "-DPROGRAM=$<TARGET_FILE:${PROJECT_NAME}_app>"
        -P "${CMAKE_CURRENT_SOURCE_DIR}/check_output.cmake"
)
