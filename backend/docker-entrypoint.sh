#!/bin/sh
set -e

./backend migrate --force
./backend db:seed --force

exec ./backend
