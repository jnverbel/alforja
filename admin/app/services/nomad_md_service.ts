// Modificado en Alforja respecto a Project NOMAD. Ver CAMBIOS.md.
import { replaceFile } from '../utils/windows_files.js'
import { writeFile } from 'node:fs/promises'
import { dirname, join } from 'node:path'
import { randomUUID } from 'node:crypto'
import { ensureDirectoryExists, getFile } from '../utils/fs.js'

/**
 * Manages the user-editable `ALFORJA.md` file that is injected as a system prompt
 * during chat completions. The file lives in the admin storage directory
 * (`/app/storage/ALFORJA.md` in the container, `/opt/project-nomad/storage/ALFORJA.md`
 * on the host), so an end user can also edit it directly on disk. The file is
 * created lazily on the first save — a missing or empty file simply means no
 * custom prompt is injected.
 */
export class NomadMdService {
  static STORAGE_PATH = 'storage/ALFORJA.md'
  /** Name used before the project was renamed; read until the first save. */
  static LEGACY_PATH = 'storage/NOMAD.md'

  private get filePath(): string {
    return join(process.cwd(), NomadMdService.STORAGE_PATH)
  }

  /**
   * Read the raw file contents. Returns an empty string when the file does not
   * exist yet (the editor renders a template client-side in that case).
   */
  async read(): Promise<string> {
    const content =
      (await getFile(this.filePath, 'string')) ??
      (await getFile(join(process.cwd(), NomadMdService.LEGACY_PATH), 'string'))
    return content ?? ''
  }

  /**
   * Persist the file. Written atomically (tmp file + rename) so a concurrent
   * on-disk edit never observes a half-written file.
   */
  async write(content: string): Promise<void> {
    const filePath = this.filePath
    await ensureDirectoryExists(dirname(filePath))
    const tmpPath = `${filePath}.tmp.${randomUUID()}`
    await writeFile(tmpPath, content, 'utf-8')
    await replaceFile(tmpPath, filePath)
  }

  /**
   * The trimmed contents suitable for injection as a system message, or `null`
   * when the file is missing or blank (so chat behaviour is unchanged).
   */
  async getSystemPrompt(): Promise<string | null> {
    const content = (await this.read()).trim()
    return content.length > 0 ? content : null
  }
}
