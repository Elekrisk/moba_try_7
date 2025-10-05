#!/bin/bash

set -e



echo "SSH:ing in to server..."
ssh server "cd build_release && ./release.sh"