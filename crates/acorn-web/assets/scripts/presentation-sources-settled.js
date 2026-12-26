// SPDX-License-Identifier: MIT
// Resolve once the presentation dialog's project list has rested and no project is being dragged.
do {
    await new Promise((resolve) => setTimeout(resolve, 400));
} while (document.querySelector('.presentation-sources [data-dragging]'));
return true;
