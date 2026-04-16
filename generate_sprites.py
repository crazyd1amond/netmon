#!/usr/bin/env python3
"""
Generate pixel art sprites for Data Wraiths game.
Creates 8 frames (4 idle + 4 walk) for bitling and cachix.
"""

import os
import sys
from PIL import Image, ImageDraw

# Color palette (RGB)
COLORS = {
    # Bitling (ghost)
    'bitling_main': (79, 195, 247),    # #4FC3F7
    'bitling_highlight': (255, 255, 255),  # #FFFFFF
    'bitling_shadow': (25, 118, 210),  # #1976D2
    'bitling_eye_white': (255, 255, 255),
    'bitling_eye_pupil': (0, 0, 0),
    'bitling_mouth': (25, 118, 210),

    # Cachix (gold)
    'cachix_fur': (255, 183, 77),      # #FFB74D
    'cachix_shadow': (230, 81, 0),     # #E65100
    'cachix_belly': (255, 224, 178),   # #FFE0B2
    'cachix_package': (255, 215, 0),   # #FFD700
    'cachix_progress': (0, 230, 118),  # #00E676
    'cachix_progress_dark': (0, 200, 83),  # #00C853
    'cachix_eye': (0, 0, 0),
    'cachix_outline': (0, 0, 0),
}

SIZE = 64
FPS = 8

def create_bitling_idle(frame_num):
    """Create one idle frame for bitling."""
    # Frame 1-4: floating up/down + block flicker
    img = Image.new('RGBA', (SIZE, SIZE), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)

    # Base vertical offset for floating animation
    y_offset = 0
    if frame_num == 2:  # up
        y_offset = -2
    elif frame_num == 4:  # down
        y_offset = 1

    # Core block (3x3) at center
    core_x, core_y = 30, 32 + y_offset
    draw.rectangle([core_x, core_y, core_x+3, core_y+3], fill=COLORS['bitling_main'])
    # Highlight top edge
    draw.line([core_x, core_y, core_x+2, core_y], fill=COLORS['bitling_highlight'])
    # Shadow bottom edge
    draw.line([core_x, core_y+2, core_x+2, core_y+2], fill=COLORS['bitling_shadow'])

    # Four floating blocks (2x2) around core
    blocks = [
        (core_x-4, core_y-4),  # top-left
        (core_x+5, core_y-4),  # top-right
        (core_x-4, core_y+5),  # bottom-left
        (core_x+5, core_y+5),  # bottom-right
    ]

    # Make blocks flicker: frame 2 lights up top-right, frame 4 lights up bottom-left
    for i, (bx, by) in enumerate(blocks):
        color = COLORS['bitling_main']
        if (frame_num == 2 and i == 1) or (frame_num == 4 and i == 2):
            color = COLORS['bitling_highlight']
        draw.rectangle([bx, by, bx+2, by+2], fill=color)
        # Highlight/shadow edges
        draw.line([bx, by, bx+1, by], fill=COLORS['bitling_highlight'])
        draw.line([bx, by+1, bx+1, by+1], fill=COLORS['bitling_shadow'])

    # Eyes (white with black pupils)
    draw.point((core_x+1, core_y+1), fill=COLORS['bitling_eye_white'])
    draw.point((core_x+1, core_y+1), fill=COLORS['bitling_eye_pupil'])  # overdraw?
    # Actually need separate points
    draw.point((core_x, core_y+1), fill=COLORS['bitling_eye_white'])
    draw.point((core_x+2, core_y+1), fill=COLORS['bitling_eye_white'])
    draw.point((core_x, core_y+1), fill=COLORS['bitling_eye_pupil'])
    draw.point((core_x+2, core_y+1), fill=COLORS['bitling_eye_pupil'])

    # Mouth (vertical line "|" as 0/1 symbol)
    draw.line([core_x+1, core_y+4, core_x+1, core_y+6], fill=COLORS['bitling_mouth'])

    return img

def create_bitling_walk(frame_num):
    """Create one walk frame for bitling (rightward movement + wave)."""
    img = Image.new('RGBA', (SIZE, SIZE), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)

    # Horizontal offset: each frame moves 4px right
    x_offset = (frame_num - 1) * 4

    # Core block
    core_x, core_y = 30 + x_offset, 32
    draw.rectangle([core_x, core_y, core_x+3, core_y+3], fill=COLORS['bitling_main'])
    draw.line([core_x, core_y, core_x+2, core_y], fill=COLORS['bitling_highlight'])
    draw.line([core_x, core_y+2, core_x+2, core_y+2], fill=COLORS['bitling_shadow'])

    # Four blocks with wave pattern
    # Wave: block vertical positions change per frame
    wave_offsets = [0, -2, 0, 2]  # top-left, top-right, bottom-left, bottom-right
    if frame_num == 2:
        wave_offsets = [-2, 0, 1, -1]
    elif frame_num == 3:
        wave_offsets = [0, 2, -2, 0]
    elif frame_num == 4:
        wave_offsets = [2, 0, 0, 2]

    blocks = [
        (core_x-4, core_y-4 + wave_offsets[0]),
        (core_x+5, core_y-4 + wave_offsets[1]),
        (core_x-4, core_y+5 + wave_offsets[2]),
        (core_x+5, core_y+5 + wave_offsets[3]),
    ]

    for bx, by in blocks:
        draw.rectangle([bx, by, bx+2, by+2], fill=COLORS['bitling_main'])
        draw.line([bx, by, bx+1, by], fill=COLORS['bitling_highlight'])
        draw.line([bx, by+1, bx+1, by+1], fill=COLORS['bitling_shadow'])

    # Eyes
    draw.point((core_x, core_y+1), fill=COLORS['bitling_eye_white'])
    draw.point((core_x+2, core_y+1), fill=COLORS['bitling_eye_white'])
    draw.point((core_x, core_y+1), fill=COLORS['bitling_eye_pupil'])
    draw.point((core_x+2, core_y+1), fill=COLORS['bitling_eye_pupil'])

    # Mouth
    draw.line([core_x+1, core_y+4, core_x+1, core_y+6], fill=COLORS['bitling_mouth'])

    return img

def create_cachix_idle(frame_num):
    """Create one idle frame for cachix (squirrel with package)."""
    img = Image.new('RGBA', (SIZE, SIZE), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)

    # Body center
    center_x, center_y = 32, 32

    # Tilt: frame 2 left, frame 4 right
    tilt = 0
    if frame_num == 2:
        tilt = -2
    elif frame_num == 4:
        tilt = 2

    # Head (6x6 circle-ish)
    head_x, head_y = center_x - 3 + tilt, center_y - 10
    # Draw rough circle
    for dx in range(6):
        for dy in range(6):
            if (dx-2.5)**2 + (dy-2.5)**2 <= 9:  # radius ~3
                draw.point((head_x+dx, head_y+dy), fill=COLORS['cachix_fur'])

    # Body (8x8 ellipse)
    body_x, body_y = center_x - 4 + tilt, center_y - 4
    for dx in range(8):
        for dy in range(8):
            if ((dx-3.5)/4)**2 + ((dy-3.5)/3)**2 <= 1:
                draw.point((body_x+dx, body_y+dy), fill=COLORS['cachix_fur'])

    # Belly (lighter area)
    belly_x, belly_y = body_x + 1, body_y + 4
    for dx in range(6):
        for dy in range(4):
            if ((dx-2.5)/3)**2 + ((dy-1.5)/2)**2 <= 1:
                draw.point((belly_x+dx, belly_y+dy), fill=COLORS['cachix_belly'])

    # Progress bar on belly (green)
    bar_x, bar_y = belly_x, belly_y + 1
    draw.rectangle([bar_x, bar_y, bar_x+5, bar_y+1], fill=COLORS['cachix_progress'])
    draw.point((bar_x, bar_y), fill=COLORS['cachix_progress_dark'])
    draw.point((bar_x+5, bar_y), fill=COLORS['cachix_progress_dark'])

    # Tail (triangle)
    tail_x, tail_y = center_x + 2 + tilt, center_y - 2
    for dy in range(4):
        width = 3 - dy
        draw.line([tail_x, tail_y+dy, tail_x+width-1, tail_y+dy], fill=COLORS['cachix_fur'])

    # Feet (four 2x2 blocks)
    feet_pos = [
        (center_x - 6, center_y + 4),  # front-left
        (center_x + 4, center_y + 4),  # front-right
        (center_x - 8, center_y + 2),  # back-left
        (center_x + 6, center_y + 2),  # back-right
    ]
    for fx, fy in feet_pos:
        draw.rectangle([fx, fy, fx+2, fy+2], fill=COLORS['cachix_shadow'])

    # Package (golden box, shifts with tilt)
    package_x, package_y = center_x - 2 + tilt, center_y - 2
    if frame_num == 2:
        package_x -= 1
    elif frame_num == 4:
        package_x += 1
    draw.rectangle([package_x, package_y, package_x+3, package_y+3], fill=COLORS['cachix_package'])
    # Box detail
    draw.line([package_x, package_y, package_x+3, package_y], fill=COLORS['bitling_highlight'])
    draw.line([package_x, package_y, package_x, package_y+3], fill=COLORS['bitling_highlight'])

    # Eyes (black dots)
    draw.point((head_x+1, head_y+2), fill=COLORS['cachix_eye'])
    draw.point((head_x+4, head_y+2), fill=COLORS['cachix_eye'])

    return img

def create_cachix_walk(frame_num):
    """Create one walk frame for cachix (hopping)."""
    img = Image.new('RGBA', (SIZE, SIZE), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)

    # Hopping animation
    # Frame 1: neutral
    # Frame 2: up (jump)
    # Frame 3: forward (landing)
    # Frame 4: neutral shifted right

    x_offset = 0
    y_offset = 0
    if frame_num == 2:
        y_offset = -3
    elif frame_num == 3:
        x_offset = 6
        y_offset = -1
    elif frame_num == 4:
        x_offset = 6

    # Body center
    center_x, center_y = 32 + x_offset, 32 + y_offset

    # Head
    head_x, head_y = center_x - 3, center_y - 10
    for dx in range(6):
        for dy in range(6):
            if (dx-2.5)**2 + (dy-2.5)**2 <= 9:
                draw.point((head_x+dx, head_y+dy), fill=COLORS['cachix_fur'])

    # Body
    body_x, body_y = center_x - 4, center_y - 4
    for dx in range(8):
        for dy in range(8):
            if ((dx-3.5)/4)**2 + ((dy-3.5)/3)**2 <= 1:
                draw.point((body_x+dx, body_y+dy), fill=COLORS['cachix_fur'])

    # Belly
    belly_x, belly_y = body_x + 1, body_y + 4
    for dx in range(6):
        for dy in range(4):
            if ((dx-2.5)/3)**2 + ((dy-1.5)/2)**2 <= 1:
                draw.point((belly_x+dx, belly_y+dy), fill=COLORS['cachix_belly'])

    # Progress bar
    bar_x, bar_y = belly_x, belly_y + 1
    draw.rectangle([bar_x, bar_y, bar_x+5, bar_y+1], fill=COLORS['cachix_progress'])
    draw.point((bar_x, bar_y), fill=COLORS['cachix_progress_dark'])
    draw.point((bar_x+5, bar_y), fill=COLORS['cachix_progress_dark'])

    # Tail (wagging)
    tail_x, tail_y = center_x + 2, center_y - 2
    tail_shape = 3
    if frame_num == 2:
        tail_shape = 2
    elif frame_num == 3:
        tail_shape = 4
    for dy in range(4):
        width = tail_shape - dy
        if width > 0:
            draw.line([tail_x, tail_y+dy, tail_x+width-1, tail_y+dy], fill=COLORS['cachix_fur'])

    # Feet (hopping pattern)
    if frame_num == 2:  # jump: front feet up
        feet_pos = [
            (center_x - 6, center_y + 6),  # front-left raised
            (center_x + 4, center_y + 6),  # front-right raised
            (center_x - 8, center_y + 2),  # back-left on ground
            (center_x + 6, center_y + 2),  # back-right on ground
        ]
    elif frame_num == 3:  # landing: all down
        feet_pos = [
            (center_x - 6, center_y + 4),
            (center_x + 4, center_y + 4),
            (center_x - 8, center_y + 2),
            (center_x + 6, center_y + 2),
        ]
    else:  # neutral
        feet_pos = [
            (center_x - 6, center_y + 4),
            (center_x + 4, center_y + 4),
            (center_x - 8, center_y + 2),
            (center_x + 6, center_y + 2),
        ]

    for fx, fy in feet_pos:
        draw.rectangle([fx, fy, fx+2, fy+2], fill=COLORS['cachix_shadow'])

    # Package (bounces)
    package_x, package_y = center_x - 2, center_y - 2
    if frame_num == 2:
        package_y -= 4  # bounce up
    elif frame_num == 3:
        package_y -= 2  # coming down
    draw.rectangle([package_x, package_y, package_x+3, package_y+3], fill=COLORS['cachix_package'])
    draw.line([package_x, package_y, package_x+3, package_y], fill=COLORS['bitling_highlight'])
    draw.line([package_x, package_y, package_x, package_y+3], fill=COLORS['bitling_highlight'])

    # Eyes
    draw.point((head_x+1, head_y+2), fill=COLORS['cachix_eye'])
    draw.point((head_x+4, head_y+2), fill=COLORS['cachix_eye'])

    return img

def main():
    # Check if PIL is installed
    try:
        import PIL
    except ImportError:
        print("PIL (Pillow) not installed. Installing...")
        os.system("pip3 install Pillow")

    from PIL import Image, ImageDraw

    # Create directories
    species = ['bitling', 'cachix']
    for s in species:
        os.makedirs(f'assets/sprites/{s}', exist_ok=True)

    # Generate bitling frames
    print("Generating bitling frames...")
    for i in range(1, 5):
        img = create_bitling_idle(i)
        img.save(f'assets/sprites/bitling/idle_{i:02d}.png')
        img = create_bitling_walk(i)
        img.save(f'assets/sprites/bitling/walk_{i:02d}.png')

    # Generate cachix frames
    print("Generating cachix frames...")
    for i in range(1, 5):
        img = create_cachix_idle(i)
        img.save(f'assets/sprites/cachix/idle_{i:02d}.png')
        img = create_cachix_walk(i)
        img.save(f'assets/sprites/cachix/walk_{i:02d}.png')

    print("Done! Generated 16 PNG files (8 per species).")

if __name__ == '__main__':
    main()