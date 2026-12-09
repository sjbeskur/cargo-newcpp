add_executable(${PROJECT_NAME}_tests smoke_test.cpp)
target_link_libraries(${PROJECT_NAME}_tests PRIVATE ${PROJECT_NAME}_lib)

add_test(NAME ${PROJECT_NAME}.smoke COMMAND ${PROJECT_NAME}_tests)
