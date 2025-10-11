#!/bin/bash

set -e



echo "SSH:ing in to server..."
ssh -t server "cd build_release && ./release.sh"