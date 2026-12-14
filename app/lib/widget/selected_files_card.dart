import 'package:flutter/material.dart';
import 'package:localsend_app/gen/strings.g.dart';
import 'package:localsend_app/model/cross_file.dart';
import 'package:localsend_app/pages/selected_files_page.dart';
import 'package:localsend_app/provider/selection/selected_sending_files_provider.dart';
import 'package:localsend_app/util/native/file_picker.dart';
import 'package:localsend_app/widget/custom_icon_button.dart';
import 'package:localsend_app/widget/dialogs/add_file_dialog.dart';
import 'package:localsend_app/widget/file_thumbnail.dart';
import 'package:localsend_isolates/util/file_size_helper.dart';
import 'package:refena_flutter/refena_flutter.dart';
import 'package:routerino/routerino.dart';

/// The files selected for sending, with controls to add, edit and clear them.
class SelectedFilesCard extends StatelessWidget {
  final List<CrossFile> files;
  final List<FilePickerOption> pickerOptions;
  final EdgeInsetsGeometry margin;

  const SelectedFilesCard({required this.files, required this.pickerOptions, required this.margin});

  @override
  Widget build(BuildContext context) {
    return Card(
      margin: margin,
      child: Padding(
        padding: const EdgeInsetsDirectional.only(start: 15, top: 5, bottom: 15),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Row(
              children: [
                Text(
                  t.sendTab.selection.title,
                  style: Theme.of(context).textTheme.titleMedium,
                ),
                const Spacer(),
                CustomIconButton(
                  onPressed: () => context.ref.redux(selectedSendingFilesProvider).dispatch(ClearSelectionAction()),
                  child: Icon(Icons.close, color: Theme.of(context).colorScheme.secondary),
                ),
                const SizedBox(width: 5),
              ],
            ),
            const SizedBox(height: 5),
            Text(t.sendTab.selection.files(files: files.length)),
            Text(t.sendTab.selection.size(size: files.fold(0, (prev, curr) => prev + curr.size).asReadableFileSize)),
            const SizedBox(height: 10),
            SizedBox(
              height: defaultThumbnailSize,
              child: ListView.builder(
                scrollDirection: Axis.horizontal,
                itemCount: files.length,
                itemBuilder: (context, index) {
                  final file = files[index];
                  return Padding(
                    padding: const EdgeInsets.only(right: 10),
                    child: SmartFileThumbnail.fromCrossFile(file),
                  );
                },
              ),
            ),
            const SizedBox(height: 10),
            Row(
              mainAxisAlignment: MainAxisAlignment.end,
              children: [
                TextButton(
                  style: TextButton.styleFrom(
                    foregroundColor: Theme.of(context).colorScheme.onSurface,
                  ),
                  onPressed: () async {
                    await context.push(() => const SelectedFilesPage());
                  },
                  child: Text(t.general.edit),
                ),
                const SizedBox(width: 15),
                ElevatedButton.icon(
                  style: ElevatedButton.styleFrom(
                    backgroundColor: Theme.of(context).colorScheme.primary,
                    foregroundColor: Theme.of(context).colorScheme.onPrimary,
                  ),
                  onPressed: () async {
                    if (pickerOptions.length == 1) {
                      // open directly
                      await context.ref.global.dispatchAsync(
                        PickFileAction(
                          option: pickerOptions.first,
                          context: context,
                        ),
                      );
                      return;
                    }
                    await AddFileDialog.open(
                      context: context,
                      options: pickerOptions,
                    );
                  },
                  icon: const Icon(Icons.add),
                  label: Text(t.general.add),
                ),
                const SizedBox(width: 15),
              ],
            ),
          ],
        ),
      ),
    );
  }
}
