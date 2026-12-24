import { Injectable } from '@nestjs/common';
import { AppError } from '../../common/errors/app-error.js';
import type { Resource } from '../../generated/prisma/client.js';
import type {
  CreateResourceDto,
  ResourceQueryDto,
  UpdateResourceDto,
} from './dto/resource.dto.js';
import {
  ResourcesRepository,
  type PaginatedResult,
} from './resources.repository.js';

@Injectable()
export class ResourcesService {
  constructor(private readonly resourcesRepo: ResourcesRepository) {}

  async findAll(
    userId: string,
    query: ResourceQueryDto,
  ): Promise<PaginatedResult<Resource>> {
    return this.resourcesRepo.findPaginated(userId, query);
  }

  async findOne(id: string, userId: string): Promise<Resource> {
    const resource = await this.resourcesRepo.findOne(id, userId);
    // Domain errors only; AppErrorFilter maps them to HTTP
    if (!resource) throw new AppError('not_found', `Resource ${id} not found`);
    // Guard against cross-user access (belt-and-suspenders; repo already filters)
    if (resource.userId !== userId) {
      throw new AppError('forbidden', 'Access denied');
    }
    return resource;
  }

  async create(dto: CreateResourceDto, userId: string): Promise<Resource> {
    return this.resourcesRepo.create(userId, dto);
  }

  async update(
    id: string,
    dto: UpdateResourceDto,
    userId: string,
  ): Promise<Resource> {
    await this.findOne(id, userId); // ownership check
    return this.resourcesRepo.update(id, dto);
  }

  async remove(id: string, userId: string): Promise<void> {
    await this.findOne(id, userId); // ownership check
    await this.resourcesRepo.softDelete(id);
  }
}
