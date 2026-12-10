cmake_minimum_required(VERSION 3.16)
project(arjy-documents LANGUAGES NONE)

set(MEETING "all" CACHE STRING "Meeting date YYYY-MM-DD, filename substring, path to an .adoc file, or all")
set(YEAR "" CACHE STRING "Year for MEETING=all (default: latest)")
set(ARJY_FORCE_DOCKER OFF CACHE BOOL "Use Docker even if asciidoctor-pdf is installed")
# Meeting minutes are named meetings/YYYY/YYYY-MM-DD_<meeting>.adoc; other .adoc files there are includes.
set(ARJY_DATE_GLOB "[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]*.adoc")

if(MEETING STREQUAL "all")
  if(NOT YEAR)
    file(GLOB YEARS RELATIVE "${CMAKE_SOURCE_DIR}/meetings" "${CMAKE_SOURCE_DIR}/meetings/2[0-9][0-9][0-9]")
    list(SORT YEARS ORDER DESCENDING)
    if(NOT YEARS)
      message(FATAL_ERROR "No meeting years found")
    endif()
    list(GET YEARS 0 YEAR)
  endif()
  file(GLOB SOURCES CONFIGURE_DEPENDS "${CMAKE_SOURCE_DIR}/meetings/${YEAR}/${ARJY_DATE_GLOB}")
elseif(MEETING MATCHES "\\.adoc$")
  get_filename_component(SOURCES "${MEETING}" ABSOLUTE BASE_DIR "${CMAKE_SOURCE_DIR}")
  if(NOT EXISTS "${SOURCES}")
    message(FATAL_ERROR "No document at ${MEETING}")
  endif()
elseif(MEETING MATCHES "^([0-9][0-9][0-9][0-9])-[0-9][0-9]-[0-9][0-9]$")
  file(GLOB SOURCES CONFIGURE_DEPENDS "${CMAKE_SOURCE_DIR}/meetings/${CMAKE_MATCH_1}/${MEETING}*.adoc")
else()
  file(GLOB_RECURSE CANDIDATES CONFIGURE_DEPENDS "${CMAKE_SOURCE_DIR}/meetings/${ARJY_DATE_GLOB}")
  set(SOURCES "")
  foreach(candidate IN LISTS CANDIDATES)
    get_filename_component(name "${candidate}" NAME)
    string(FIND "${name}" "${MEETING}" position)
    if(NOT position EQUAL -1)
      list(APPEND SOURCES "${candidate}")
    endif()
  endforeach()
endif()
if(NOT SOURCES)
  message(FATAL_ERROR "No documents match the selection: MEETING=${MEETING}, YEAR=${YEAR}")
endif()

find_program(ASCIIDOCTOR_PDF_EXECUTABLE asciidoctor-pdf)
if(ASCIIDOCTOR_PDF_EXECUTABLE AND NOT ARJY_FORCE_DOCKER)
  set(ARJY_RENDER "${ASCIIDOCTOR_PDF_EXECUTABLE}")
  set(ARJY_OUTPUT_DIR "${CMAKE_BINARY_DIR}")
  message(STATUS "Renderer: ${ASCIIDOCTOR_PDF_EXECUTABLE}")
else()
  find_program(DOCKER_EXECUTABLE docker)
  if(NOT DOCKER_EXECUTABLE)
    message(FATAL_ERROR "Install asciidoctor-pdf or Docker to export PDFs")
  endif()
  file(STRINGS "${CMAKE_SOURCE_DIR}/container.conf" lines REGEX "^container=")
  if(NOT lines)
    message(FATAL_ERROR "Missing container= entry in container.conf")
  endif()
  list(GET lines 0 image)
  string(REGEX REPLACE "^container=" "" image "${image}")
  string(STRIP "${image}" image)
  if(NOT image)
    message(FATAL_ERROR "Empty container image in container.conf")
  endif()
  set(ARJY_RENDER "${DOCKER_EXECUTABLE}" run --rm
      --volume "${CMAKE_SOURCE_DIR}:/documents:ro"
      --volume "${CMAKE_BINARY_DIR}:/output"
      --workdir /documents "${image}" asciidoctor-pdf)
  set(ARJY_OUTPUT_DIR /output)
  message(STATUS "Renderer: Docker ${image}")
endif()

# Conservatively track shared includes, themes and images. Archive sources stay unchanged.
file(GLOB_RECURSE SHARED CONFIGURE_DEPENDS
  "${CMAKE_SOURCE_DIR}/header/*" "${CMAKE_SOURCE_DIR}/theme/*" "${CMAKE_SOURCE_DIR}/img/*")
file(GLOB_RECURSE MEETING_IMAGES CONFIGURE_DEPENDS
  "${CMAKE_SOURCE_DIR}/meetings/*.png" "${CMAKE_SOURCE_DIR}/meetings/*.jpg"
  "${CMAKE_SOURCE_DIR}/meetings/*.jpeg" "${CMAKE_SOURCE_DIR}/meetings/*.svg"
  "${CMAKE_SOURCE_DIR}/booklets/*.png" "${CMAKE_SOURCE_DIR}/booklets/*.jpg"
  "${CMAKE_SOURCE_DIR}/booklets/*.jpeg" "${CMAKE_SOURCE_DIR}/booklets/*.svg")

# Resolve literal local includes recursively, including future shared action files.
function(arjy_includes source visited result)
  if("${source}" IN_LIST visited OR NOT EXISTS "${source}")
    set(${result} "" PARENT_SCOPE)
    return()
  endif()
  list(APPEND visited "${source}")
  get_filename_component(directory "${source}" DIRECTORY)
  file(STRINGS "${source}" includes REGEX "^include::")
  set(dependencies "${source}")
  foreach(line IN LISTS includes)
    if(line MATCHES "^include::([^[]+)\\[")
      get_filename_component(path "${CMAKE_MATCH_1}" ABSOLUTE BASE_DIR "${directory}")
      if(EXISTS "${path}")
        arjy_includes("${path}" "${visited}" nested)
        list(APPEND dependencies ${nested})
      endif()
    endif()
  endforeach()
  set(${result} "${dependencies}" PARENT_SCOPE)
endfunction()

# Git version attributes for the documents; always runs, rewrites version.adoc only on change.
set(ARJY_VERSION_FILE "${CMAKE_SOURCE_DIR}/version.adoc")
add_custom_target(git-version
  COMMAND "${CMAKE_COMMAND}" -DARJY_CMD=version "-DARJY_ROOT=${CMAKE_SOURCE_DIR}"
    -P "${CMAKE_SOURCE_DIR}/cmake/arjy_tools.cmake"
  BYPRODUCTS "${ARJY_VERSION_FILE}" VERBATIM)

set(PDFS "")
foreach(source IN LISTS SOURCES)
  get_filename_component(name "${source}" NAME_WE)
  file(RELATIVE_PATH relative "${CMAKE_SOURCE_DIR}" "${source}")
  set(pdf "${CMAKE_BINARY_DIR}/${name}.pdf")
  arjy_includes("${source}" "" includes)
  # Reconfigure when includes change so newly introduced dependencies are discovered.
  set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS ${includes})
  add_custom_command(OUTPUT "${pdf}"
    DEPENDS ${includes} ${SHARED} ${MEETING_IMAGES}
      "${CMAKE_SOURCE_DIR}/container.conf" "${CMAKE_SOURCE_DIR}/CMakeLists.txt"
      "${ARJY_VERSION_FILE}"
    COMMAND ${ARJY_RENDER} --failure-level ERROR
      -r asciidoctor-mathematical -r asciidoctor-diagram
      -a source-highlighter=pygments -a allow-uri-read -a mermaid
      -o "${ARJY_OUTPUT_DIR}/${name}.pdf" "${relative}"
    COMMAND "${CMAKE_COMMAND}" "-DARJY_PDFS=${pdf}" -DARJY_CMD=check
      -P "${CMAKE_SOURCE_DIR}/cmake/arjy_tools.cmake"
    WORKING_DIRECTORY "${CMAKE_SOURCE_DIR}"
    COMMENT "Rendering ${name}.pdf" VERBATIM)
  list(APPEND PDFS "${pdf}")
endforeach()
add_custom_target(verify DEPENDS ${PDFS}
  COMMAND "${CMAKE_COMMAND}" -DARJY_CMD=check "-DARJY_PDFS=${PDFS}"
    -P "${CMAKE_SOURCE_DIR}/cmake/arjy_tools.cmake" VERBATIM)
add_dependencies(verify git-version)
add_custom_target(meeting-pdf ALL DEPENDS verify)
add_custom_target(meetings
  COMMAND "${CMAKE_COMMAND}" -DARJY_CMD=list "-DARJY_ROOT=${CMAKE_SOURCE_DIR}"
    -P "${CMAKE_SOURCE_DIR}/cmake/arjy_tools.cmake" VERBATIM)
