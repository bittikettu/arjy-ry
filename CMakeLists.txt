cmake_minimum_required(VERSION 3.16)
project(arjy-documents LANGUAGES NONE)

set(MEETING "all" CACHE STRING "Meeting date YYYY-MM-DD, filename substring, path to an .adoc file, or all")
set(YEAR "" CACHE STRING "Year for MEETING=all (default: latest)")
set(ARJY_FORCE_DOCKER OFF CACHE BOOL "Use Docker even if asciidoctor-pdf is installed")
# Meeting minutes are named meetings/YYYY/YYYY-MM-DD_<meeting>.adoc; other .adoc files there are includes.
set(ARJY_DATE_GLOB "[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]*.adoc")

set(SOURCES "")
if(MEETING STREQUAL "all")
  # No meetings yet is fine: the build still has the booklets. An explicit YEAR must match.
  set(year_given "${YEAR}")
  if(NOT YEAR)
    # CONFIGURE_DEPENDS: the first year folder created later triggers a reconfigure.
    file(GLOB YEARS CONFIGURE_DEPENDS RELATIVE "${CMAKE_SOURCE_DIR}/meetings"
      "${CMAKE_SOURCE_DIR}/meetings/2[0-9][0-9][0-9]")
    list(SORT YEARS ORDER DESCENDING)
    if(YEARS)
      list(GET YEARS 0 YEAR)
    endif()
  endif()
  if(YEAR)
    file(GLOB SOURCES CONFIGURE_DEPENDS "${CMAKE_SOURCE_DIR}/meetings/${YEAR}/${ARJY_DATE_GLOB}")
  endif()
  if(NOT SOURCES)
    if(year_given)
      message(FATAL_ERROR "No meeting minutes in meetings/${YEAR}")
    endif()
    message(STATUS "No meeting minutes found; building the booklets only")
  endif()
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
if(NOT SOURCES AND NOT MEETING STREQUAL "all")
  message(FATAL_ERROR "No documents match the selection: MEETING=${MEETING}")
endif()

# Booklets: every booklets/<name>/*.adoc is a document of its own, as in the CI render.
file(GLOB BOOKLETS CONFIGURE_DEPENDS "${CMAKE_SOURCE_DIR}/booklets/*/*.adoc")
list(SORT BOOKLETS)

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

# Adds the render rule for one document, once, and returns its PDF path in result.
# A booklet chosen with MEETING=path is both selected and a booklet: it gets one rule.
function(arjy_pdf source result)
  get_filename_component(name "${source}" NAME_WE)
  set(pdf "${CMAKE_BINARY_DIR}/${name}.pdf")
  set(${result} "${pdf}" PARENT_SCOPE)
  get_property(owner GLOBAL PROPERTY "ARJY_PDF_${name}")
  if(owner STREQUAL source)
    return()
  elseif(owner)
    message(FATAL_ERROR "Two documents render to ${name}.pdf: ${owner} and ${source}")
  endif()
  set_property(GLOBAL PROPERTY "ARJY_PDF_${name}" "${source}")
  file(RELATIVE_PATH relative "${CMAKE_SOURCE_DIR}" "${source}")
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
endfunction()

# Targets:
#   meeting-pdf          the selected minutes (none when there are no meetings yet)
#   booklet-pdf          every booklet
#   booklet-<name>       one booklet, e.g. booklet-saannot
#   verify               checks the PDFs of the default build
# The default build is the selected minutes, plus the booklets when MEETING=all; with a
# single document selected, the booklets are built only on request.
set(MEETING_PDFS "")
foreach(source IN LISTS SOURCES)
  arjy_pdf("${source}" pdf)
  list(APPEND MEETING_PDFS "${pdf}")
endforeach()
add_custom_target(meeting-pdf ALL DEPENDS ${MEETING_PDFS})

set(BOOKLET_PDFS "")
foreach(source IN LISTS BOOKLETS)
  arjy_pdf("${source}" pdf)
  list(APPEND BOOKLET_PDFS "${pdf}")
  get_filename_component(name "${source}" NAME_WE)
  add_custom_target("booklet-${name}" DEPENDS "${pdf}")
  add_dependencies("booklet-${name}" git-version)
endforeach()
set(DEFAULT_PDFS ${MEETING_PDFS})
if(MEETING STREQUAL "all")
  add_custom_target(booklet-pdf ALL DEPENDS ${BOOKLET_PDFS})
  list(APPEND DEFAULT_PDFS ${BOOKLET_PDFS})
else()
  add_custom_target(booklet-pdf DEPENDS ${BOOKLET_PDFS})
endif()
add_dependencies(meeting-pdf git-version)
add_dependencies(booklet-pdf git-version)
list(LENGTH MEETING_PDFS meeting_count)
list(LENGTH BOOKLET_PDFS booklet_count)
message(STATUS "Documents: ${meeting_count} selected by MEETING, ${booklet_count} booklets")

if(DEFAULT_PDFS)
  add_custom_target(verify DEPENDS ${DEFAULT_PDFS}
    COMMAND "${CMAKE_COMMAND}" -DARJY_CMD=check "-DARJY_PDFS=${DEFAULT_PDFS}"
      -P "${CMAKE_SOURCE_DIR}/cmake/arjy_tools.cmake" VERBATIM)
else()
  add_custom_target(verify COMMAND "${CMAKE_COMMAND}" -E echo "No documents to verify" VERBATIM)
endif()
add_dependencies(verify git-version)
add_custom_target(meetings
  COMMAND "${CMAKE_COMMAND}" -DARJY_CMD=list "-DARJY_ROOT=${CMAKE_SOURCE_DIR}"
    -P "${CMAKE_SOURCE_DIR}/cmake/arjy_tools.cmake" VERBATIM)
