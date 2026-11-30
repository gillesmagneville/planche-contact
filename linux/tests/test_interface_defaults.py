# -*- coding: utf-8 -*-
"""
Default settings of the GRAPHICAL INTERFACE: "File name" is ticked (file
name under each photo) and the theme is "System", whereas the command line,
without --profile, still puts no caption and keeps the "light" theme
(default_profile() unchanged, which existing scripts depend on).
"""
from portfolio.config import Config
from portfolio.contactsheet import ContactSheetGenerator
from portfolio.presentation import (
    default_profile, interface_default_profile, load_profile, resolve_theme,
    save_profile,
)
from portfolio.thumbnail import ThumbnailGenerator
from PIL import Image


def test_the_command_line_default_profile_still_has_no_caption():
    profile = default_profile()
    assert profile.captions.fields == []
    assert profile.layout.caption_position == "none"


def test_the_interface_default_shows_the_file_name_below_each_photo():
    profile = interface_default_profile()
    assert profile.captions.fields == ["filename"]
    assert profile.layout.caption_position == "below"


def test_the_command_line_default_theme_is_still_light():
    assert default_profile().theme.mode == "light"


def test_the_interface_default_theme_is_the_system_theme():
    assert interface_default_profile().theme.mode == "system"
    assert interface_default_profile().theme.custom == default_profile().theme.custom


def test_the_system_theme_keeps_the_sheets_and_the_pdf_light():
    """A JPEG sheet or a PDF is a static image: in "System" mode it uses the
    light palette, exactly as with the "light" theme."""
    assert resolve_theme(interface_default_profile().theme) == resolve_theme(default_profile().theme)


def test_the_interface_default_differs_from_the_command_line_default():
    """It is this difference that makes the interface always pass its
    profile to the CLI (--profile): without it, the default caption would
    never be applied."""
    assert interface_default_profile() != default_profile()


def test_the_interface_default_keeps_every_other_setting_of_the_default_profile():
    base, gui = default_profile(), interface_default_profile()
    assert gui.theme.custom == base.theme.custom
    assert gui.layout.template == base.layout.template
    assert gui.layout.per_page == base.layout.per_page
    assert gui.layout.page_format == base.layout.page_format
    assert gui.captions.show_gps is False
    assert gui.captions.lines == base.captions.lines


def test_the_interface_default_survives_a_save_and_load(tmp_path):
    path = tmp_path / "profil.json"
    save_profile(interface_default_profile(), path)
    assert load_profile(path) == interface_default_profile()


def test_a_sheet_made_with_the_interface_default_carries_the_file_names(tmp_path):
    photos = tmp_path / "photos"
    photos.mkdir()
    images = []
    for name in ("alpha.jpg", "beta.jpg"):
        Image.new("RGB", (80, 60), (200, 100, 50)).save(photos / name)
        images.append({"path": photos / name, "filename": name})
    config = Config(input_dir=photos, output_dir=tmp_path / "out", profile=interface_default_profile())
    gen = ContactSheetGenerator(config, ThumbnailGenerator(config))
    gen.create_contact_sheet(images, 1, 1)
    texts = [run.text for run in gen.last_text_runs]
    assert "alpha.jpg" in texts and "beta.jpg" in texts
